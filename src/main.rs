//! eyes1te — Inspection and visibility layer.
//! "Sightline for local state, screens, docs, and context. Look first, touch second."

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use std::io;

use eyes1te::perception; // The real functionality lives here

const ACCENT: Color = Color::Rgb(0x52, 0xFF, 0xB8);
const BG: Color = Color::Rgb(0x07, 0x11, 0x0F);
const DIM: Color = Color::Rgb(0x6D, 0xA8, 0x96);

fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut menu_selection: usize = 0;
    let menu_items = [
        "Scan Local State (Capture + OCR)",
        "View Recent Captures",
        "Context Docs",
        "Attach to s0cial",
        "Quit",
    ];
    let mut last_event: Option<perception::PerceptionEvent> = None;
    let mut pending_capture = false;

    loop {
        terminal.draw(|f| {
            if let Some(event) = &last_event {
                draw_result(f, event);
            } else {
                draw(f, &menu_items, menu_selection, pending_capture);
            }
        })?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            if last_event.is_some() {
                // Any key clears the result screen
                last_event = None;
                continue;
            }

            if pending_capture {
                match key.code {
                    KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') => {
                        pending_capture = false;
                        match perception::api::capture_and_ocr() {
                            Ok(event) => {
                                let _ = persist_event(&event);
                                last_event = Some(event);
                            }
                            Err(e) => {
                                println!("Capture failed: {}", e);
                            }
                        }
                    }
                    KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {
                        pending_capture = false;
                    }
                    _ => {}
                }
                continue;
            }

            match key.code {
                KeyCode::Up => menu_selection = menu_selection.saturating_sub(1),
                KeyCode::Down => {
                    if menu_selection < menu_items.len() - 1 {
                        menu_selection += 1;
                    }
                }
                KeyCode::Enter => match menu_selection {
                    0 => {
                        pending_capture = true;
                    }
                    4 => break,
                    _ => {}
                },
                KeyCode::Char('q') | KeyCode::Esc => break,
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}

fn draw(f: &mut Frame, menu_items: &[&str], selected: usize, pending_capture: bool) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(BG)), area);

    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT))
        .title(Span::styled(
            " eyes1te ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ));

    let inner = outer.inner(area);
    f.render_widget(outer, area);

    let badge = vec![
        Line::from(Span::styled(
            "┌─────────────────────┐",
            Style::default().fg(ACCENT),
        )),
        Line::from(Span::styled(
            "│ e y e s 1 t e       │",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "└─────────────────────┘",
            Style::default().fg(ACCENT),
        )),
        Line::from(Span::styled(
            "look first, touch second",
            Style::default().fg(DIM),
        )),
    ];

    let mut content = badge;
    content.push(Line::from(""));

    if pending_capture {
        content.push(Line::from(Span::styled(
            "CAPTURE RECEIPT",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )));
        content.push(Line::from(""));
        content.push(Line::from(Span::styled(
            "source: primary display via macOS ScreenCaptureKit",
            Style::default().fg(DIM),
        )));
        content.push(Line::from(Span::styled(
            "writes: sanitized PNG under ~/.eyes1te/captures/",
            Style::default().fg(DIM),
        )));
        content.push(Line::from(Span::styled(
            "audit: JSON event + audit.jsonl under ~/.eyes1te/",
            Style::default().fg(DIM),
        )));
        content.push(Line::from(Span::styled(
            "retention: local files remain until manually removed",
            Style::default().fg(DIM),
        )));
        content.push(Line::from(""));
        content.push(Line::from(Span::styled(
            "enter/y approve capture  n/Esc cancel",
            Style::default().fg(ACCENT),
        )));
    } else {
        for (i, item) in menu_items.iter().enumerate() {
            let prefix = if i == selected { "▶ " } else { "  " };
            let style = if i == selected {
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(DIM)
            };
            content.push(Line::from(Span::styled(
                format!("{}{}", prefix, item),
                style,
            )));
        }
    }

    content.push(Line::from(""));
    content.push(Line::from(Span::styled(
        "↑/↓ enter  q quit  •  pure visibility, no mystery writes",
        Style::default().fg(DIM),
    )));

    let para = Paragraph::new(content).alignment(Alignment::Center);
    f.render_widget(para, inner);
}

fn draw_result(f: &mut Frame, event: &perception::PerceptionEvent) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(BG)), area);

    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT))
        .title(Span::styled(
            " eyes1te — Capture Result ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ));

    let inner = outer.inner(area);
    f.render_widget(outer, area);

    let v = &event.validation_report;
    let ocr = event
        .structured_data
        .get("ocr")
        .and_then(|o| o.get("full_text"))
        .and_then(|t| t.as_str())
        .unwrap_or("(see artifact + json)");
    let artifact = event
        .structured_data
        .get("capture_artifact")
        .and_then(|p| p.as_str())
        .unwrap_or("n/a");

    let lines = vec![
        Line::from(Span::styled(
            "REAL PERCEPTION EVENT (SIV-MDP enforced)",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("Kind: {:?}   ID: {}", event.kind, event.id)),
        Line::from(format!("Timestamp: {}", event.timestamp)),
        Line::from(""),
        Line::from(Span::styled(
            "PROVENANCE (db3-ready)",
            Style::default().fg(ACCENT),
        )),
        Line::from(format!("  source_hash: {}", hex_encode(&event.source_hash))),
        Line::from(format!(
            "  sanitized_hash: {}",
            hex_encode(&event.sanitized_hash)
        )),
        Line::from(""),
        Line::from(Span::styled(
            "SIV-MDP VALIDATION REPORT",
            Style::default().fg(ACCENT),
        )),
        Line::from(format!(
            "  risk_score: {}   layers: {}",
            v.risk_score,
            v.layers_passed.join(", ")
        )),
        Line::from(format!("  anomalies: [{}]", v.anomalies.join(", "))),
        Line::from(format!(
            "  sanitization: {} @ {}",
            v.sanitization_applied, v.validated_at
        )),
        Line::from(""),
        Line::from(Span::styled(
            "CAPTURE ARTIFACT (sanitized PNG)",
            Style::default().fg(ACCENT),
        )),
        Line::from(format!("  {}", artifact)),
        Line::from(""),
        Line::from(Span::styled(
            "OCR (Apple Vision on-device, post-SIV-MDP)",
            Style::default().fg(ACCENT),
        )),
        Line::from(ocr.chars().take(280).collect::<String>()),
        Line::from(""),
        Line::from(Span::styled(
            "Press any key to return to menu  •  look first",
            Style::default().fg(DIM),
        )),
    ];

    let para = Paragraph::new(lines).alignment(Alignment::Center);
    f.render_widget(para, inner);
}

/// Alpha modular persistence: writes a JSONL audit log + individual event files.
/// This gives immediate SOC2-like auditability (append-only, hashed, structured)
/// and allows other tools (db3, r1teup, etc.) to consume the data cleanly.
fn persist_event(event: &perception::PerceptionEvent) -> Result<()> {
    use std::fs::{OpenOptions, create_dir_all};
    use std::io::Write;

    let base = dirs::home_dir().unwrap_or_default().join(".eyes1te");
    create_dir_all(&base)?;

    // 1. Append to audit log (immutable append-only — core SOC2 property)
    let audit_path = base.join("audit.jsonl");
    let mut audit = OpenOptions::new()
        .create(true)
        .append(true)
        .open(audit_path)?;
    writeln!(audit, "{}", serde_json::to_string(event)?)?;

    // 2. Write individual event for modular consumption by the ecosystem
    let event_path = base.join(format!("{}.json", event.id));
    std::fs::write(event_path, serde_json::to_string_pretty(event)?)?;

    println!("Perception event persisted (modular + auditable).");
    Ok(())
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
