use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const EVENT_SCHEMA_VERSION: u32 = 1;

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
