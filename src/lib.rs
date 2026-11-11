//! Canonical eyes1te library surface.

pub mod capture;
pub mod graphics;
pub mod model;
pub mod ocr;
pub mod paths;
pub mod perception;
pub mod store;
pub mod surface;
pub mod thumbnail;
pub mod tui;
pub mod ui;
pub mod verify;

pub use model::{DoctorReport, InspectionOutcome, PerceptionEvent, WindowRecord, WindowsReport};
pub use paths::AppPaths;
pub use surface::{EventCard, Outcome};
