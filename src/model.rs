use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const EVENT_SCHEMA_VERSION: u32 = 1;

/// Stable phrases that identify what went wrong.
///
/// The terminal surface matches on these to explain a failure in plain
/// language instead of printing a framework's error chain. They live next to
/// the model because they are the contract between the capture path and the
/// surface, and because a marker that is only defined in one of the two
/// ends is a marker that will drift.
pub mod failure {
    /// The operating system would not let eyes1te record the screen.
    pub const SCREEN_RECORDING: &str = "screen-recording-unavailable";
    /// The requested display is not attached.
    pub const NO_SUCH_DISPLAY: &str = "no-such-display";
    /// The requested window is not shareable.
    pub const NO_SUCH_WINDOW: &str = "no-such-window";
    /// The private store could not be written.
    pub const STORE_UNWRITABLE: &str = "store-unwritable";
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Inspect,
    Capture,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidationCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrLine {
    pub text: String,
    pub confidence: f32,
    /// Normalized Vision bounding box, origin at the bottom-left of the image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrSummary {
    pub line_count: usize,
    pub character_count: usize,
    pub mean_confidence: f32,
    pub text_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerceptionEvent {
    pub schema_version: u32,
    pub id: Uuid,
    pub observed_at: DateTime<Utc>,
    pub kind: EventKind,
    pub accepted: bool,
    pub source: String,
    pub media_type: String,
    pub byte_length: u64,
    pub dimensions: Option<[u32; 2]>,
    pub source_sha256: String,
    pub sanitized_sha256: String,
    pub artifact_path: Option<String>,
    pub ocr: Option<OcrSummary>,
    pub checks: Vec<ValidationCheck>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectionOutcome {
    pub event: PerceptionEvent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_lines: Option<Vec<OcrLine>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowRecord {
    pub window_id: u32,
    pub title: String,
    pub application_name: String,
    pub bundle_identifier: String,
    pub pid: i32,
    pub layer: i32,
    pub on_screen: bool,
    pub width: f64,
    pub height: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowsReport {
    pub schema_version: u32,
    pub windows: Vec<WindowRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub version: String,
    pub data_root: String,
    pub event_count: usize,
    pub checks: Vec<DoctorCheck>,
}

impl DoctorReport {
    pub fn healthy(&self) -> bool {
        self.checks.iter().all(|check| check.ok)
    }
}
