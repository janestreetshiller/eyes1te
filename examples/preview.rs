//! Render the dashboard and the overlay to the terminal as text, and write
//! the overlay out as an SVG for the documentation.
//!
//! Usage:
//!
//! ```text
//! cargo run --example preview              # print both surfaces as text
//! cargo run --example preview -- docs/assets/overlay.svg
//! ```
//!
//! The SVG is written from the same buffer the terminal shows, so the
//! documentation cannot drift from the implementation.

use chrono::{TimeZone, Utc};
use eyes1te::graphics::capabilities::GraphicsProtocol;
use eyes1te::graphics::cell::CellMetrics;
use eyes1te::model::{EventKind, OcrSummary, PerceptionEvent};
use eyes1te::tui::app::App;
use eyes1te::tui::{dashboard, overlay};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use uuid::Uuid;

/// The size of one character cell in the exported drawing.
const CELL_WIDTH: u32 = 9;
const CELL_HEIGHT: u32 = 18;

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

/// The color of a cell, as a hex string.
fn hex(color: Color, fallback: &str) -> String {
    match color {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Reset => fallback.to_string(),
        _ => fallback.to_string(),
    }
}

/// Escape the characters that are not safe in XML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Draw a buffer as an SVG.
fn to_svg(buffer: &Buffer, title: &str) -> String {
    let width = u32::from(buffer.area.width) * CELL_WIDTH;
    let height = u32::from(buffer.area.height) * CELL_HEIGHT;
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"0 0 {width} {height}\" role=\"img\" aria-labelledby=\"title desc\">\n"
    ));
    svg.push_str(&format!("<title id=\"title\">{title}</title>\n"));
    svg.push_str(
        "<desc id=\"desc\">The eyes1te capture overlay, drawn from the same buffer the terminal \
         shows. The surface carries no path, no identifier, and no complete digest.</desc>\n",
    );
    svg.push_str(
        "<defs><style>text{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;\
         font-size:15px;white-space:pre}</style></defs>\n",
    );
    svg.push_str(&format!(
        "<rect width=\"{width}\" height=\"{height}\" fill=\"#000000\"/>\n"
    ));

    // Background runs first, then the text on top of them.
    for y in 0..buffer.area.height {
        let mut x = 0;
        while x < buffer.area.width {
            let cell = &buffer[(x, y)];
            let background = hex(cell.bg, "#000000");
            let mut run = 1;
            while x + run < buffer.area.width
                && hex(buffer[(x + run, y)].bg, "#000000") == background
            {
                run += 1;
            }
            if background != "#000000" {
                svg.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{CELL_HEIGHT}\" fill=\"{background}\"/>\n",
                    u32::from(x) * CELL_WIDTH,
                    u32::from(y) * CELL_HEIGHT,
                    u32::from(run) * CELL_WIDTH
                ));
            }
            x += run;
        }
    }

    for y in 0..buffer.area.height {
        let mut x = 0;
        while x < buffer.area.width {
            let cell = &buffer[(x, y)];
            let foreground = hex(cell.fg, "#EEEDE7");
            let mut run = String::new();
            let mut length = 0;
            while x + length < buffer.area.width {
                let next = &buffer[(x + length, y)];
                if hex(next.fg, "#EEEDE7") != foreground {
                    break;
                }
                run.push_str(next.symbol());
                length += 1;
            }
            if !run.trim().is_empty() {
                svg.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" fill=\"{foreground}\">{}</text>\n",
                    u32::from(x) * CELL_WIDTH,
                    u32::from(y) * CELL_HEIGHT + 14,
                    escape(&run)
                ));
            }
            x += length.max(1);
        }
    }

    svg.push_str("</svg>\n");
    svg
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

    if let Some(path) = std::env::args().nth(1) {
        let svg = to_svg(
            terminal.backend().buffer(),
            "eyes1te capture overlay on the Ouros surface",
        );
        std::fs::write(&path, svg).expect("the drawing is written");
        eprintln!("wrote {path}");
    }
}
