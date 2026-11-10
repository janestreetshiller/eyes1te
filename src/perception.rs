use crate::model::{
    EVENT_SCHEMA_VERSION, EventKind, InspectionOutcome, OcrSummary, PerceptionEvent,
    ValidationCheck,
};
use crate::ocr;
use crate::paths::{AppPaths, write_private};
use crate::store;
use anyhow::{Context, Result, anyhow, bail};
use chrono::Utc;
use image::{DynamicImage, ImageFormat, ImageReader};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Cursor;
use std::path::Path;
use uuid::Uuid;

pub const MAX_INPUT_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_IMAGE_PIXELS: u64 = 100_000_000;

#[derive(Debug, Clone)]
pub struct InspectOptions {
    pub kind: EventKind,
    pub source_label: Option<String>,
    pub retain_artifact: bool,
    pub run_ocr: bool,
    /// Use the fast Apple Vision pass instead of the accurate one.
    pub ocr_fast: bool,
}

impl Default for InspectOptions {
    fn default() -> Self {
        Self {
            kind: EventKind::Inspect,
            source_label: None,
            retain_artifact: false,
            run_ocr: false,
            ocr_fast: false,
        }
    }
}

#[derive(Debug)]
struct Analysis {
    media_type: String,
    source_hash: String,
    sanitized_hash: String,
    sanitized: Vec<u8>,
    dimensions: [u32; 2],
    checks: Vec<ValidationCheck>,
    warnings: Vec<String>,
}

pub fn inspect_path(
    paths: &AppPaths,
    source: &Path,
    options: InspectOptions,
) -> Result<InspectionOutcome> {
    let metadata =
        fs::metadata(source).with_context(|| format!("could not inspect {}", source.display()))?;
    if !metadata.is_file() {
        bail!("input is not a regular file: {}", source.display());
    }
    if metadata.len() > MAX_INPUT_BYTES {
        bail!(
            "input is {} bytes; maximum accepted size is {} bytes",
            metadata.len(),
            MAX_INPUT_BYTES
        );
    }
    let bytes = fs::read(source).with_context(|| format!("could not read {}", source.display()))?;
    let analysis = analyze(&bytes, source.extension().and_then(|value| value.to_str()))?;
    let id = Uuid::new_v4();

    let artifact_path = if options.retain_artifact {
        let path = paths.artifact_path(id);
        write_private(&path, &analysis.sanitized)?;
        Some(path)
    } else {
        None
    };

    let (ocr_summary, ocr_text, ocr_lines) = if options.run_ocr {
        let temporary;
        let ocr_path = if let Some(path) = artifact_path.as_ref() {
            path.as_path()
        } else {
            temporary = paths.temporary_path("ocr");
            write_private(&temporary, &analysis.sanitized)?;
            temporary.as_path()
        };
        let recognized = ocr::recognize(
            ocr_path,
            if options.ocr_fast {
                ocr::RecognitionLevel::Fast
            } else {
                ocr::RecognitionLevel::Accurate
            },
        );
        if artifact_path.is_none() {
            let _ = fs::remove_file(ocr_path);
        }
        let lines = recognized?;
        let text = lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let mean_confidence = if lines.is_empty() {
            0.0
        } else {
            lines.iter().map(|line| line.confidence).sum::<f32>() / lines.len() as f32
        };
        let summary = OcrSummary {
            line_count: lines.len(),
            character_count: text.chars().count(),
            mean_confidence,
            text_sha256: sha256(text.as_bytes()),
        };
        (Some(summary), Some(text), Some(lines))
    } else {
        (None, None, None)
    };

    let source_label = options.source_label.unwrap_or_else(|| {
        source
            .canonicalize()
            .unwrap_or_else(|_| source.to_path_buf())
            .display()
            .to_string()
    });
    let event = PerceptionEvent {
        schema_version: EVENT_SCHEMA_VERSION,
        id,
        observed_at: Utc::now(),
        kind: options.kind,
        accepted: true,
        source: source_label,
        media_type: analysis.media_type,
        byte_length: metadata.len(),
        dimensions: Some(analysis.dimensions),
        source_sha256: analysis.source_hash,
        sanitized_sha256: analysis.sanitized_hash,
        artifact_path: artifact_path.map(|path| path.display().to_string()),
        ocr: ocr_summary,
        checks: analysis.checks,
        warnings: analysis.warnings,
    };
    store::append(paths, &event)?;
    Ok(InspectionOutcome {
        event,
        ocr_text,
        ocr_lines,
    })
}

fn analyze(bytes: &[u8], extension: Option<&str>) -> Result<Analysis> {
    let mut checks = vec![ValidationCheck {
        name: "size_limit".into(),
        passed: true,
        detail: format!("{} bytes <= {} bytes", bytes.len(), MAX_INPUT_BYTES),
    }];
    let inferred = infer::get(bytes).ok_or_else(|| anyhow!("unrecognized file signature"))?;
    let media_type = inferred.mime_type().to_string();
    checks.push(ValidationCheck {
        name: "magic_number".into(),
        passed: media_type.starts_with("image/"),
        detail: media_type.clone(),
    });
    if !media_type.starts_with("image/") {
        bail!("unsupported media type {media_type}; eyes1te currently accepts images");
    }

    let mut reader = ImageReader::new(Cursor::new(bytes));
    reader.set_format(
        ImageFormat::from_extension(inferred.extension())
            .ok_or_else(|| anyhow!("image format {} is unsupported", inferred.extension()))?,
    );
    let (width, height) = reader
        .into_dimensions()
        .context("image header could not be decoded")?;
    let pixels = u64::from(width) * u64::from(height);
    if pixels > MAX_IMAGE_PIXELS {
        bail!("image contains {pixels} pixels; maximum is {MAX_IMAGE_PIXELS}");
    }
    checks.push(ValidationCheck {
        name: "pixel_limit".into(),
        passed: true,
        detail: format!("{width}x{height} ({pixels} pixels)"),
    });

    let image = image::load_from_memory(bytes).context("image payload could not be decoded")?;
    checks.push(ValidationCheck {
        name: "full_decode".into(),
        passed: true,
        detail: "pixel payload decoded successfully".into(),
    });
    let sanitized = encode_png(&image)?;
    checks.push(ValidationCheck {
        name: "metadata_strip".into(),
        passed: true,
        detail: "decoded pixels re-encoded as a metadata-free PNG".into(),
    });

    let mut warnings = Vec::new();
    if let Some(extension) = extension
        && !(extension.eq_ignore_ascii_case(inferred.extension())
            || media_type == "image/jpeg"
                && ["jpg", "jpeg"]
                    .iter()
                    .any(|value| extension.eq_ignore_ascii_case(value)))
    {
        warnings.push(format!(
            "extension .{extension} does not match detected .{} payload",
            inferred.extension()
        ));
    }

    Ok(Analysis {
        media_type,
        source_hash: sha256(bytes),
        sanitized_hash: sha256(&sanitized),
        sanitized,
        dimensions: [width, height],
        checks,
        warnings,
    })
}

fn encode_png(image: &DynamicImage) -> Result<Vec<u8>> {
    let mut output = Cursor::new(Vec::new());
    image
        .write_to(&mut output, ImageFormat::Png)
        .context("could not create canonical sanitized PNG")?;
    Ok(output.into_inner())
}

fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};
    use tempfile::TempDir;

    fn sample_png() -> Vec<u8> {
        let image = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(3, 2, Rgba([4, 8, 15, 255])));
        encode_png(&image).unwrap()
    }

    #[test]
    fn validates_and_canonicalizes_png() {
        let bytes = sample_png();
        let analysis = analyze(&bytes, Some("png")).unwrap();
        assert_eq!(analysis.dimensions, [3, 2]);
        assert_eq!(analysis.media_type, "image/png");
        assert_eq!(analysis.checks.len(), 5);
        assert!(analysis.warnings.is_empty());
    }

    #[test]
    fn rejects_unknown_payload() {
        let error = analyze(b"not an image", Some("png")).unwrap_err();
        assert!(error.to_string().contains("unrecognized file signature"));
    }

    #[test]
    fn records_extension_mismatch_as_warning() {
        let analysis = analyze(&sample_png(), Some("jpg")).unwrap();
        assert_eq!(analysis.warnings.len(), 1);
    }

    #[test]
    fn writes_provenance_and_retains_only_when_requested() {
        let temporary = TempDir::new().unwrap();
        let paths = AppPaths::from_root(temporary.path().join("state")).unwrap();
        let source = temporary.path().join("source.png");
        let source_bytes = sample_png();
        fs::write(&source, &source_bytes).unwrap();

        let first = inspect_path(&paths, &source, InspectOptions::default()).unwrap();
        assert!(first.event.artifact_path.is_none());
        assert_eq!(fs::read(&source).unwrap(), source_bytes);

        let retained = inspect_path(
            &paths,
            &source,
            InspectOptions {
                retain_artifact: true,
                ..InspectOptions::default()
            },
        )
        .unwrap();
        let artifact = retained.event.artifact_path.as_ref().unwrap();
        assert!(Path::new(artifact).is_file());

        let events = store::load(&paths, None).unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].id, retained.event.id);
        assert_eq!(events[1].id, first.event.id);
    }
}
