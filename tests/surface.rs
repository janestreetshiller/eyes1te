//! The surface must not leak internals.
//!
//! This test renders the real dashboard and the real overlay into a buffer
//! and reads the text off the screen. Anything that appears there is
//! something an operator can see, so the test asserts that no path, no
//! identifier, no digest, and no framework name reaches it.
//!
//! The same internals are still available through the ledger and through
//! `--json`. That is the point: they are moved, not destroyed.

use chrono::{TimeZone, Utc};
use eyes1te::graphics::capabilities::GraphicsProtocol;
use eyes1te::graphics::cell::CellMetrics;
use eyes1te::model::{EventKind, OcrSummary, PerceptionEvent};
use eyes1te::tui::app::App;
use eyes1te::tui::{dashboard, overlay};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use uuid::Uuid;

/// A path that must never appear on the screen.
const SECRET_PATH: &str = "/Users/someone/Documents/Private Ledger/tax-return.png";

/// The identifier that must never appear on the screen.
const SECRET_ID: &str = "9f2c17b4-88aa-4c11-9e02-1a2b3c4d5e6f";

/// A digest that must never appear on the screen in full.
const SECRET_DIGEST: &str = "c0214236504e8f19b7d3c6a2e5f0b8d4a19c7e3f2b6d0a48";

fn event(kind: EventKind, source: &str) -> PerceptionEvent {
    PerceptionEvent {
        schema_version: 1,
        id: Uuid::parse_str(SECRET_ID).expect("a fixed identifier"),
        observed_at: Utc.with_ymd_and_hms(2026, 10, 20, 20, 29, 47).unwrap(),
        kind,
        accepted: true,
        source: source.to_string(),
        media_type: "image/png".to_string(),
        byte_length: 2048,
        dimensions: Some([2560, 1440]),
        source_sha256: "a".repeat(64),
        sanitized_sha256: SECRET_DIGEST.to_string(),
        artifact_path: Some(SECRET_PATH.to_string()),
        ocr: Some(OcrSummary {
            line_count: 47,
            character_count: 900,
            mean_confidence: 0.98,
            text_sha256: "b".repeat(64),
        }),
        checks: Vec::new(),
        warnings: Vec::new(),
    }
}

/// The text of a rendered buffer.
fn text_of(buffer: &Buffer) -> String {
    buffer.content().iter().map(|cell| cell.symbol()).collect()
}

/// Render the dashboard into a buffer of the given size.
fn render_dashboard(width: u16, height: u16) -> String {
    let events = vec![
        event(EventKind::Capture, "display:3:2560x1440"),
        event(EventKind::Inspect, SECRET_PATH),
    ];
    let mut app = App::new(events, GraphicsProtocol::Raster, CellMetrics::ASSUMED);
    app.set_events(app.events.clone());

    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("the test terminal starts");
    terminal
        .draw(|frame| dashboard::draw(frame, &app))
        .expect("the dashboard draws");
    text_of(terminal.backend().buffer())
}

#[test]
fn the_dashboard_never_shows_a_filesystem_path() {
    let rendered = render_dashboard(120, 40);
    assert!(
        !rendered.contains("Documents"),
        "the dashboard leaked a directory name"
    );
    assert!(
        !rendered.contains("Private Ledger"),
        "the dashboard leaked a directory name"
    );
    assert!(
        !rendered.contains("/Users"),
        "the dashboard leaked an absolute path"
    );
    assert!(
        !rendered.contains(SECRET_PATH),
        "the dashboard leaked a full path"
    );
}

#[test]
fn the_dashboard_names_the_file_that_was_inspected() {
    // The name of the file is what the operator inspected and is part of the
    // canonical ledger. Its location is an internal and is not shown.
    let rendered = render_dashboard(120, 40);
    assert!(
        rendered.contains("tax-return.png"),
        "the dashboard lost the name of the inspected file"
    );
}

#[test]
fn the_dashboard_never_shows_an_identifier() {
    let rendered = render_dashboard(120, 40);
    assert!(
        !rendered.contains(SECRET_ID),
        "the dashboard leaked an event identifier"
    );
    assert!(
        !rendered.contains("9f2c17b4"),
        "the dashboard leaked part of an event identifier"
    );
}

#[test]
fn the_dashboard_never_shows_a_full_digest() {
    let rendered = render_dashboard(120, 40);
    assert!(
        !rendered.contains(SECRET_DIGEST),
        "the dashboard leaked a complete digest"
    );
    assert!(
        !rendered.contains("c0214236504e8f19"),
        "the dashboard leaked most of a digest"
    );
}

#[test]
fn the_dashboard_never_shows_a_framework_name() {
    let rendered = render_dashboard(120, 40);
    for internal in ["ScreenCaptureKit", "Vision.framework", "AppleMetal"] {
        assert!(
            !rendered.contains(internal),
            "the dashboard leaked {internal}"
        );
    }
}

#[test]
fn the_dashboard_still_says_what_matters() {
    let rendered = render_dashboard(120, 40);
    assert!(rendered.contains("PERCEPTION LEDGER"));
    assert!(rendered.contains("CAPTURE"));
    assert!(rendered.contains("Display 3"));
    assert!(rendered.contains("READY"));
    assert!(rendered.contains("RASTER"));
}

#[test]
fn the_overlay_never_shows_a_filesystem_path() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let artifact = directory.path().join("retained.png");
    let image = image::DynamicImage::ImageRgb8(image::ImageBuffer::from_pixel(
        16,
        16,
        image::Rgb([12, 34, 56]),
    ));
    image.save(&artifact).expect("the picture is written");

    let mut source = event(EventKind::Capture, "display:3:2560x1440");
    source.artifact_path = Some(artifact.display().to_string());

    let overlay = eyes1te::tui::app::Overlay::from_event(&source, GraphicsProtocol::Raster);
    assert!(overlay.is_some(), "the overlay opens");
    let mut overlay = overlay.expect("the overlay opens");

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("the test terminal starts");
    terminal
        .draw(|frame| overlay::draw(frame, &mut overlay))
        .expect("the overlay draws");
    let rendered = text_of(terminal.backend().buffer());

    assert!(
        !rendered.contains("retained.png"),
        "the overlay leaked the artifact file name"
    );
    assert!(
        !rendered.contains(SECRET_ID),
        "the overlay leaked an event identifier"
    );
    assert!(
        !rendered.contains(SECRET_DIGEST),
        "the overlay leaked a complete digest"
    );
    assert!(
        rendered.contains("PROVENANCE"),
        "the overlay lost its provenance panel"
    );
}

#[test]
fn the_overlay_shows_a_short_fingerprint_instead_of_a_digest() {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let artifact = directory.path().join("retained.png");
    image::DynamicImage::ImageRgb8(image::ImageBuffer::from_pixel(
        16,
        16,
        image::Rgb([12, 34, 56]),
    ))
    .save(&artifact)
    .expect("the picture is written");

    let mut source = event(EventKind::Capture, "display:3:2560x1440");
    source.artifact_path = Some(artifact.display().to_string());

    let mut overlay = eyes1te::tui::app::Overlay::from_event(&source, GraphicsProtocol::Raster)
        .expect("the overlay opens");

    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("the test terminal starts");
    terminal
        .draw(|frame| overlay::draw(frame, &mut overlay))
        .expect("the overlay draws");
    let rendered = text_of(terminal.backend().buffer());

    assert!(
        rendered.contains("c021423650"),
        "the overlay lost the short fingerprint"
    );
}
