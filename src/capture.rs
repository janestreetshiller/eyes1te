use crate::model::{
    EVENT_SCHEMA_VERSION, EventKind, InspectionOutcome, WindowRecord, WindowsReport,
};
use crate::paths::AppPaths;
use crate::perception::{InspectOptions, inspect_path};
use anyhow::{Context, Result, anyhow};
use screencapturekit::screenshot_manager::{CGImageExt, ImageFormat, SCScreenshotManager};
use screencapturekit::shareable_content::SCShareableContent;
use screencapturekit::stream::{
    configuration::SCStreamConfiguration, content_filter::SCContentFilter,
};
use std::fs;

fn shareable_content() -> Result<SCShareableContent> {
    SCShareableContent::get().map_err(|error| {
        anyhow!(
            "{}: {error}. Grant Screen & System Audio Recording access to eyes1te/Terminal in System Settings, then restart it",
            crate::model::failure::SCREEN_RECORDING
        )
    })
}

fn inspect_capture(
    paths: &AppPaths,
    temporary: &std::path::Path,
    source_label: String,
    run_ocr: bool,
    ocr_fast: bool,
) -> Result<InspectionOutcome> {
    let result = inspect_path(
        paths,
        temporary,
        InspectOptions {
            kind: EventKind::Capture,
            source_label: Some(source_label),
            retain_artifact: true,
            run_ocr,
            ocr_fast,
        },
    );
    let _ = fs::remove_file(temporary);
    result
}

pub fn capture_display(
    paths: &AppPaths,
    display_index: usize,
    run_ocr: bool,
    ocr_fast: bool,
) -> Result<InspectionOutcome> {
    let content = shareable_content()?;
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
    inspect_capture(
        paths,
        &temporary,
        format!(
            "display:{}:{}x{}",
            display.display_id(),
            display.width(),
            display.height()
        ),
        run_ocr,
        ocr_fast,
    )
}

pub fn capture_window(
    paths: &AppPaths,
    window_id: u32,
    run_ocr: bool,
    ocr_fast: bool,
) -> Result<InspectionOutcome> {
    let content = shareable_content()?;
    let window = content
        .windows()
        .into_iter()
        .find(|window| window.window_id() == window_id)
        .ok_or_else(|| {
            anyhow!(
                "{}: window {window_id} is not shareable; run `eyes1te windows`",
                crate::model::failure::NO_SUCH_WINDOW
            )
        })?;
    let frame = window.frame();
    let width = frame.size.width.max(1.0).round() as u32;
    let height = frame.size.height.max(1.0).round() as u32;
    let filter = SCContentFilter::create()
        .with_window(&window)
        .build()
        .map_err(|error| anyhow!("could not build the ScreenCaptureKit window filter: {error}"))?;
    let config = SCStreamConfiguration::new()
        .with_width(width)
        .with_height(height)
        .with_shows_cursor(true);
    let image = SCScreenshotManager::capture_image(&filter, &config)
        .map_err(|error| anyhow!("ScreenCaptureKit could not capture window: {error}"))?;
    let temporary = paths.temporary_path("window");
    let temporary_text = temporary
        .to_str()
        .ok_or_else(|| anyhow!("temporary capture path is not valid UTF-8"))?;
    image
        .save(temporary_text, ImageFormat::Png)
        .context("could not save ScreenCaptureKit output")?;
    let app = window
        .owning_application()
        .map(|application| application.application_name())
        .unwrap_or_else(|| "unknown".into());
    inspect_capture(
        paths,
        &temporary,
        format!("window:{window_id}:{app}:{width}x{height}"),
        run_ocr,
        ocr_fast,
    )
}

pub fn list_windows(app: Option<&str>) -> Result<WindowsReport> {
    let content = shareable_content()?;
    let needle = app
        .map(|value| value.trim().to_lowercase())
        .filter(|value| !value.is_empty());
    let mut windows = Vec::new();
    for window in content.windows() {
        let owner = window.owning_application();
        let application_name = owner
            .as_ref()
            .map(|application| application.application_name())
            .unwrap_or_default();
        let bundle_identifier = owner
            .as_ref()
            .map(|application| application.bundle_identifier())
            .unwrap_or_default();
        let pid = owner
            .as_ref()
            .map(|application| application.process_id())
            .unwrap_or(0);
        if let Some(needle) = needle.as_deref() {
            let title = window.title().unwrap_or_default();
            let haystack = format!("{application_name} {bundle_identifier} {title}").to_lowercase();
            if !haystack.contains(needle) {
                continue;
            }
        }
        if window.window_layer() != 0 {
            continue;
        }
        let frame = window.frame();
        windows.push(WindowRecord {
            window_id: window.window_id(),
            title: window.title().unwrap_or_default(),
            application_name,
            bundle_identifier,
            pid,
            layer: window.window_layer(),
            on_screen: window.is_on_screen(),
            width: frame.size.width,
            height: frame.size.height,
            x: frame.origin.x,
            y: frame.origin.y,
        });
    }
    windows.sort_by(|left, right| {
        right
            .on_screen
            .cmp(&left.on_screen)
            .then(left.application_name.cmp(&right.application_name))
            .then(left.window_id.cmp(&right.window_id))
    });
    Ok(WindowsReport {
        schema_version: EVENT_SCHEMA_VERSION,
        windows,
    })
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
