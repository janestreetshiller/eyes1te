//! Canonical eyes1te library surface.

pub mod capture;
pub mod model;
pub mod ocr;
pub mod paths;
pub mod perception;
pub mod store;
pub mod tui;

pub use model::{DoctorReport, InspectionOutcome, PerceptionEvent};
pub use paths::AppPaths;
