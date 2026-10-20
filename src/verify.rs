//! Verify retained artifacts against the append-only event ledger.
//!
//! The ledger records the SHA-256 of every sanitized image at the moment it
//! was accepted. Re-hashing the artifact on disk proves that the bytes are
//! still the ones that were observed, which is what turns a provenance
//! record into evidence rather than a claim.

use crate::paths::AppPaths;
use crate::store;
use anyhow::Result;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;

/// The outcome of checking one retained artifact against its ledger record.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The artifact still hashes to the value recorded at acceptance.
    Intact,
    /// The artifact exists but its bytes no longer match the record.
    Tampered,
    /// The artifact recorded in the ledger is no longer on disk.
    Missing,
}

impl std::fmt::Display for State {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            State::Intact => "intact",
            State::Tampered => "tampered",
            State::Missing => "missing",
        };
        formatter.write_str(label)
    }
}

/// A single checked artifact.
#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub event_id: String,
    pub observed_at: String,
    pub artifact_path: String,
    pub expected_sha256: String,
    pub actual_sha256: Option<String>,
    pub state: State,
}

/// The result of verifying every retained artifact in the ledger.
#[derive(Debug, Clone, Serialize)]
pub struct VerificationReport {
    pub events: usize,
    pub retained: usize,
    pub intact: usize,
    pub tampered: usize,
    pub missing: usize,
    pub not_retained: usize,
    pub findings: Vec<Finding>,
}

impl VerificationReport {
    /// True when no retained artifact is tampered with or missing.
    pub fn healthy(&self) -> bool {
        self.tampered == 0 && self.missing == 0
    }

    /// Only the findings that need attention.
    pub fn failures(&self) -> Vec<&Finding> {
        self.findings
            .iter()
            .filter(|finding| finding.state != State::Intact)
            .collect()
    }
}

/// Re-hash every retained artifact and compare it to its ledger record.
pub fn verify(paths: &AppPaths) -> Result<VerificationReport> {
    let events = store::load(paths, None)?;
    let mut report = VerificationReport {
        events: events.len(),
        retained: 0,
        intact: 0,
        tampered: 0,
        missing: 0,
        not_retained: 0,
        findings: Vec::new(),
    };

    for event in events {
        let Some(artifact_path) = event.artifact_path.clone() else {
            report.not_retained += 1;
            continue;
        };
        report.retained += 1;

        let (state, actual) = match fs::read(&artifact_path) {
            Ok(bytes) => {
                let digest = hex::encode(Sha256::digest(&bytes));
                if digest == event.sanitized_sha256 {
                    (State::Intact, Some(digest))
                } else {
                    (State::Tampered, Some(digest))
                }
            }
            Err(_) => (State::Missing, None),
        };

        match state {
            State::Intact => report.intact += 1,
            State::Tampered => report.tampered += 1,
            State::Missing => report.missing += 1,
        }

        report.findings.push(Finding {
            event_id: event.id.to_string(),
            observed_at: event.observed_at.to_rfc3339(),
            artifact_path,
            expected_sha256: event.sanitized_sha256,
            actual_sha256: actual,
            state,
        });
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppPaths;
    use crate::perception::{InspectOptions, inspect_path};
    use image::{DynamicImage, ImageBuffer, ImageFormat, Rgba};
    use std::io::Cursor;
    use std::path::Path;
    use tempfile::TempDir;

    fn write_sample(path: &Path) {
        let image = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(3, 2, Rgba([4, 8, 15, 255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        fs::write(path, bytes.into_inner()).unwrap();
    }

    fn retained_artifact(temporary: &TempDir) -> (AppPaths, String) {
        let paths = AppPaths::from_root(temporary.path().join("state")).unwrap();
        let source = temporary.path().join("source.png");
        write_sample(&source);
        let outcome = inspect_path(
            &paths,
            &source,
            InspectOptions {
                retain_artifact: true,
                ..InspectOptions::default()
            },
        )
        .unwrap();
        let artifact = outcome.event.artifact_path.unwrap();
        (paths, artifact)
    }

    #[test]
    fn reports_an_untouched_artifact_as_intact() {
        let temporary = TempDir::new().unwrap();
        let (paths, _) = retained_artifact(&temporary);
        let report = verify(&paths).unwrap();
        assert_eq!(report.events, 1);
        assert_eq!(report.retained, 1);
        assert_eq!(report.intact, 1);
        assert_eq!(report.tampered, 0);
        assert_eq!(report.missing, 0);
        assert!(report.healthy());
        assert!(report.failures().is_empty());
    }

    #[test]
    fn detects_a_modified_artifact() {
        let temporary = TempDir::new().unwrap();
        let (paths, artifact) = retained_artifact(&temporary);
        fs::write(&artifact, b"not the accepted pixels").unwrap();
        let report = verify(&paths).unwrap();
        assert_eq!(report.tampered, 1);
        assert_eq!(report.intact, 0);
        assert!(!report.healthy());
        let failures = report.failures();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].state, State::Tampered);
        assert!(failures[0].actual_sha256.is_some());
        assert_ne!(
            failures[0].actual_sha256.as_deref(),
            Some(failures[0].expected_sha256.as_str())
        );
    }

    #[test]
    fn detects_a_deleted_artifact() {
        let temporary = TempDir::new().unwrap();
        let (paths, artifact) = retained_artifact(&temporary);
        fs::remove_file(&artifact).unwrap();
        let report = verify(&paths).unwrap();
        assert_eq!(report.missing, 1);
        assert!(!report.healthy());
        assert_eq!(report.failures()[0].state, State::Missing);
        assert!(report.failures()[0].actual_sha256.is_none());
    }

    #[test]
    fn skips_events_that_were_never_retained() {
        let temporary = TempDir::new().unwrap();
        let paths = AppPaths::from_root(temporary.path().join("state")).unwrap();
        let source = temporary.path().join("source.png");
        write_sample(&source);
        inspect_path(&paths, &source, InspectOptions::default()).unwrap();

        let report = verify(&paths).unwrap();
        assert_eq!(report.events, 1);
        assert_eq!(report.retained, 0);
        assert_eq!(report.not_retained, 1);
        assert!(report.healthy());
    }

    #[test]
    fn reports_an_empty_ledger_as_healthy() {
        let temporary = TempDir::new().unwrap();
        let paths = AppPaths::from_root(temporary.path().join("state")).unwrap();
        let report = verify(&paths).unwrap();
        assert_eq!(report.events, 0);
        assert!(report.healthy());
    }
}
