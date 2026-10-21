//! Render the dashboard and the overlay to the terminal as text, for review.

use chrono::{TimeZone, Utc};
use eyes1te::graphics::capabilities::GraphicsProtocol;
use eyes1te::graphics::cell::CellMetrics;
use eyes1te::model::{EventKind, OcrSummary, PerceptionEvent};
use eyes1te::tui::app::App;
use eyes1te::tui::{dashboard, overlay};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use uuid::Uuid;

fn event(
    kind: EventKind,
    source: &str,
    dimensions: [u32; 2],
    at: (i32, u32, u32, u32, u32, u32),
) -> PerceptionEvent {
    PerceptionEvent {
        schema_version: 1,
        id: Uuid::new_v4(),
        observed_at: Utc
            .with_ymd_and_hms(at.0, at.1, at.2, at.3, at.4, at.5)
            .unwrap(),
        kind: kind.clone(),
        accepted: true,
        source: source.to_string(),
        media_type: "image/png".to_string(),
        byte_length: 2048,
        dimensions: Some(dimensions),
        source_sha256: "a".repeat(64),
        sanitized_sha256: "c0214236504e8f19".to_string(),
        artifact_path: Some("/private/var/eyes1te/artifacts/2026-10-20_x.png".to_string()),
        ocr: match kind {
            EventKind::Capture => Some(OcrSummary {
                line_count: 47,
                character_count: 900,
                mean_confidence: 0.98,
                text_sha256: "b".repeat(64),
            }),
            EventKind::Inspect => None,
        },
        checks: Vec::new(),
        warnings: Vec::new(),
    }
}

fn dump(terminal: &Terminal<TestBackend>) {
    let buffer = terminal.backend().buffer();
    for y in 0..buffer.area.height {
        let mut line = String::new();
        for x in 0..buffer.area.width {
            line.push_str(buffer[(x, y)].symbol());
        }
        println!("{line}");
    }
}

fn main() {
    let events = vec![
        event(
            EventKind::Capture,
            "display:3:2560x1440",
            [2560, 1440],
            (2026, 10, 20, 20, 29, 47),
        ),
        event(
            EventKind::Inspect,
            "diagram.webp",
            [1800, 1200],
            (2026, 10, 20, 20, 23, 11),
        ),
        event(
            EventKind::Inspect,
            "reference.jpg",
            [3024, 1964],
            (2026, 10, 20, 20, 17, 2),
        ),
        event(
            EventKind::Capture,
            "display:2:1080x2560",
            [1080, 2560],
            (2026, 10, 20, 20, 12, 39),
        ),
    ];
    let mut app = App::new(events, GraphicsProtocol::Kitty, CellMetrics::ASSUMED);
    app.set_events(app.events.clone());

    let backend = TestBackend::new(120, 34);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| dashboard::draw(frame, &app)).unwrap();
    dump(&terminal);

    // The overlay, over the same dashboard.
    let directory = tempfile::tempdir().unwrap();
    let artifact = directory.path().join("retained.png");
    let mut source = event(
        EventKind::Capture,
        "display:3:2560x1440",
        [2560, 1440],
        (2026, 10, 20, 20, 29, 47),
    );
    source.artifact_path = Some(artifact.display().to_string());
    image::DynamicImage::ImageRgb8(image::ImageBuffer::from_pixel(
        640,
        360,
        image::Rgb([18, 22, 30]),
    ))
    .save(&artifact)
    .unwrap();

    let mut view =
        eyes1te::tui::app::Overlay::from_event(&source, GraphicsProtocol::Raster).unwrap();
    view.text = vec![
        "Quarterly report — revenue up 12%".to_string(),
        "Regional breakdown attached below.".to_string(),
        "Signed, Finance".to_string(),
    ];
    let backend = TestBackend::new(120, 34);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            dashboard::draw(frame, &app);
            overlay::draw(frame, &mut view);
        })
        .unwrap();
    dump(&terminal);
}
