use crate::model::{EventKind, InspectionOutcome};
use crate::paths::AppPaths;
use crate::perception::{InspectOptions, inspect_path};
use anyhow::{Context, Result, anyhow};
use screencapturekit::screenshot_manager::{CGImageExt, ImageFormat, SCScreenshotManager};
use screencapturekit::shareable_content::SCShareableContent;
use screencapturekit::stream::{
    configuration::SCStreamConfiguration, content_filter::SCContentFilter,
};
use std::fs;

pub fn capture_display(
    paths: &AppPaths,
    display_index: usize,
    run_ocr: bool,
    ocr_fast: bool,
) -> Result<InspectionOutcome> {
    let content = SCShareableContent::get().map_err(|error| {
        anyhow!(
            "{}: {error}. Grant Screen & System Audio Recording access to eyes1te/Terminal in System Settings, then restart it",
            crate::model::failure::SCREEN_RECORDING
        )
    })?;
    let displays = content.displays();
    let display = displays.get(display_index).ok_or_else(|| {
        anyhow!(
            "{}: display index {display_index} is unavailable; detected {} display(s)",
            crate::model::failure::NO_SUCH_DISPLAY,
            displays.len()
        )
    })?;
    let filter = SCContentFilter::create()
        .with_display(display)
        .with_excluding_windows(&[])
        .build()
        .map_err(|error| anyhow!("could not build the ScreenCaptureKit content filter: {error}"))?;
    let config = SCStreamConfiguration::new()
        .with_width(display.width())
        .with_height(display.height())
        .with_shows_cursor(true);
    let image = SCScreenshotManager::capture_image(&filter, &config)
        .map_err(|error| anyhow!("ScreenCaptureKit could not capture display: {error}"))?;
    let temporary = paths.temporary_path("capture");
    let temporary_text = temporary
        .to_str()
        .ok_or_else(|| anyhow!("temporary capture path is not valid UTF-8"))?;
    image
        .save(temporary_text, ImageFormat::Png)
        .context("could not save ScreenCaptureKit output")?;

    let result = inspect_path(
        paths,
        &temporary,
        InspectOptions {
            kind: EventKind::Capture,
            source_label: Some(format!(
                "display:{}:{}x{}",
                display.display_id(),
                display.width(),
                display.height()
            )),
            retain_artifact: true,
            run_ocr,
            ocr_fast,
        },
    );
    let _ = fs::remove_file(&temporary);
    result
}

pub fn display_summary() -> Result<Vec<String>> {
    let content = SCShareableContent::get()
        .map_err(|error| anyhow!("ScreenCaptureKit permission check failed: {error}"))?;
    Ok(content
        .displays()
        .iter()
        .enumerate()
        .map(|(index, display)| {
            format!(
                "index {index}: display {} ({}x{})",
                display.display_id(),
                display.width(),
                display.height()
            )
        })
        .collect())
}
