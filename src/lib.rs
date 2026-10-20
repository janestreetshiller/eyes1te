//! Canonical eyes1te library surface.

pub mod capture;
pub mod graphics;
pub mod model;
pub mod ocr;
pub mod paths;
pub mod perception;
pub mod store;
pub mod thumbnail;
pub mod tui;
pub mod verify;

pub use model::{DoctorReport, InspectionOutcome, PerceptionEvent};
pub use paths::AppPaths;
