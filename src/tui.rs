use crate::capture;
use crate::graphics;
use crate::model::{InspectionOutcome, PerceptionEvent};
use crate::paths::AppPaths;
use crate::store;
use crate::thumbnail::Thumbnail;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::style::Print;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use image::DynamicImage;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};
use std::fs;
use std::io::{self, Stdout};
use std::path::Path;
use std::time::Duration;

const TEAL: Color = Color::Rgb(90, 220, 200);
const INK: Color = Color::Rgb(215, 225, 235);
const MUTED: Color = Color::Rgb(120, 140, 155);
const AMBER: Color = Color::Rgb(240, 185, 90);

/// The capture overlay.
///
/// It shows the sanitized screencap, the recognized text, and the provenance
/// identity of the capture. The recognized text lives only in this struct: it
/// is never written to the ledger and never leaves the process.
struct Overlay {
    event: PerceptionEvent,
    image: DynamicImage,
    /// The sanitized PNG, handed to the terminal when it can display images.
    png: Vec<u8>,
    /// Recognized text, in memory only.
    ocr_lines: Vec<String>,
    /// First visible OCR line.
    scroll: u16,
    /// Raster cache keyed by the cell grid it was rendered for.
    cached: Option<(u16, u16, Thumbnail)>,
    /// The inner area of the view panel, in screen coordinates.
    view_rect: Option<Rect>,
    /// The cell grid the preview was last emitted for.
    emitted: Option<(u16, u16)>,
    /// Whether the preview was already transmitted to the terminal.
    transmitted: bool,
    /// Whether the terminal can display images directly.
    kitty: bool,
}

impl Overlay {
    fn from_outcome(outcome: &InspectionOutcome) -> Option<Self> {
        let path = outcome.event.artifact_path.as_ref()?;
        let bytes = fs::read(path).ok()?;
        let image = image::load_from_memory(&bytes).ok()?;
        let ocr_lines = outcome
            .ocr_text
            .as_deref()
            .map(|text| text.lines().map(|line| line.to_string()).collect())
            .unwrap_or_default();
        Some(Self {
            event: outcome.event.clone(),
            image,
            png: bytes,
            ocr_lines,
            scroll: 0,
            cached: None,
            view_rect: None,
            emitted: None,
            transmitted: false,
            kitty: graphics::kitty_supported(),
        })
    }

    /// The raster for a given cell grid, recomputed only when the size changes.
    fn thumbnail(&mut self, cols: u16, rows: u16) -> Option<&Thumbnail> {
        let stale = match &self.cached {
            Some((cached_cols, cached_rows, _)) => *cached_cols != cols || *cached_rows != rows,
            None => true,
        };
        if stale {
            self.cached = Some((cols, rows, Thumbnail::from_image(&self.image, cols, rows)));
        }
        self.cached.as_ref().map(|(_, _, thumbnail)| thumbnail)
    }

    /// Scroll the recognized text. The scroll is bounded by the text itself.
    fn scroll_by(&mut self, delta: i32) {
        let last = u16::try_from(self.ocr_lines.len())
            .unwrap_or(u16::MAX)
            .saturating_sub(1);
        let current = i32::from(self.scroll);
        let next = (current + delta).clamp(0, i32::from(last));
        self.scroll = u16::try_from(next).unwrap_or(0);
    }
}

pub fn run(paths: &AppPaths) -> Result<()> {
    let mut terminal = start_terminal()?;
    let result = run_loop(&mut terminal, paths);
    stop_terminal(&mut terminal)?;
    result
}

fn start_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn stop_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn run_loop(terminal: &mut Terminal<CrosstermBackend<Stdout>>, paths: &AppPaths) -> Result<()> {
    let mut events = store::load(paths, Some(12))?;
    let mut message = "Ready — look first, touch second.".to_string();
    let mut overlay: Option<Overlay> = None;
    loop {
        terminal.draw(|frame| {
            render(frame, paths, &events, &message);
            if let Some(overlay) = overlay.as_mut() {
                render_overlay(frame, overlay);
            }
        })?;
        if let Some(overlay) = overlay.as_mut() {
            emit_preview(terminal, overlay)?;
        }
        if !event::poll(Duration::from_millis(250))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        match key.code {
            // Escape always closes the overlay. It never deletes the ledger
            // event and never touches the retained artifact.
            KeyCode::Esc => {
                if let Some(closed) = overlay.take() {
                    emit_delete(terminal, &closed)?;
                }
            }
            KeyCode::Char('q') => {
                if let Some(closed) = overlay.take() {
                    emit_delete(terminal, &closed)?;
                } else {
                    break;
                }
            }
            KeyCode::Up => {
                if let Some(overlay) = overlay.as_mut() {
                    overlay.scroll_by(-1);
                }
            }
            KeyCode::Down => {
                if let Some(overlay) = overlay.as_mut() {
                    overlay.scroll_by(1);
                }
            }
            KeyCode::PageUp => {
                if let Some(overlay) = overlay.as_mut() {
                    overlay.scroll_by(-10);
                }
            }
            KeyCode::PageDown => {
                if let Some(overlay) = overlay.as_mut() {
                    overlay.scroll_by(10);
                }
            }
            KeyCode::Char('r') => {
                events = store::load(paths, Some(12))?;
                message = "Event ledger refreshed.".into();
            }
            KeyCode::Char('c') => {
                if overlay.is_some() {
                    continue;
                }
                message = "Capturing display 0…".into();
                terminal.draw(|frame| render(frame, paths, &events, &message))?;
                match capture::capture_display(paths, 0, true, true) {
                    Ok(outcome) => {
                        message = format!(
                            "Captured {} — {}",
                            outcome.event.id,
                            outcome
                                .event
                                .artifact_path
                                .as_deref()
                                .unwrap_or("artifact unavailable")
                        );
                        events = store::load(paths, Some(12))?;
                        overlay = Overlay::from_outcome(&outcome);
                        if overlay.is_none() {
                            message =
                                "Captured, but the sanitized image could not be read back.".into();
                        }
                    }
                    Err(error) => message = format!("Capture failed: {error:#}"),
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Hand the sanitized PNG to the terminal when it can display images.
///
/// The terminal paints the graphic above the cell content, so the panel only
/// needs to reserve the space. The payload is sent once and reused whenever
/// the panel is resized.
fn emit_preview(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    overlay: &mut Overlay,
) -> Result<()> {
    if !overlay.kitty {
        return Ok(());
    }
    let Some(rect) = overlay.view_rect else {
        return Ok(());
    };
    let (columns, rows) = (rect.width, rect.height);
    if columns == 0 || rows == 0 {
        return Ok(());
    }
    if overlay.emitted == Some((columns, rows)) {
        return Ok(());
    }

    let mut sequence = graphics::move_to(rect.y, rect.x);
    if overlay.transmitted {
        sequence.push_str(&graphics::kitty_place(columns, rows));
    } else {
        overlay.transmitted = true;
        sequence.push_str(&graphics::kitty_transmit(&overlay.png, columns, rows));
    }
    overlay.emitted = Some((columns, rows));
    execute!(terminal.backend_mut(), Print(sequence))?;
    Ok(())
}

/// Remove the preview so it does not outlive the overlay.
fn emit_delete(terminal: &mut Terminal<CrosstermBackend<Stdout>>, overlay: &Overlay) -> Result<()> {
    if overlay.kitty && overlay.transmitted {
        execute!(terminal.backend_mut(), Print(graphics::kitty_delete()))?;
    }
    Ok(())
}

fn render(
    frame: &mut ratatui::Frame<'_>,
    paths: &AppPaths,
    events: &[PerceptionEvent],
    message: &str,
) {
    let area = frame.area();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Min(8),
            Constraint::Length(4),
        ])
        .split(area);
    render_header(frame, rows[0]);
    render_metrics(frame, rows[1], paths, events);
    render_events(frame, rows[2], events);
    render_footer(frame, rows[3], message);
}

fn render_header(frame: &mut ratatui::Frame<'_>, area: Rect) {
    let title = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(
                "EYES",
                Style::default().fg(INK).add_modifier(Modifier::BOLD),
            ),
            Span::styled("1", Style::default().fg(TEAL).add_modifier(Modifier::BOLD)),
            Span::styled("TE", Style::default().fg(INK).add_modifier(Modifier::BOLD)),
        ]),
        Line::styled(
            "PRIVATE VISUAL INSPECTION  /  ON-DEVICE PROVENANCE",
            Style::default().fg(MUTED),
        ),
    ])
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(TEAL)),
    );
    frame.render_widget(title, area);
}

fn render_metrics(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    paths: &AppPaths,
    events: &[PerceptionEvent],
) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ])
        .split(area);
    let captures = events
        .iter()
        .filter(|event| matches!(event.kind, crate::model::EventKind::Capture))
        .count();
    metric(
        frame,
        columns[0],
        "LEDGER",
        &format!("{} recent events", events.len()),
        TEAL,
    );
    metric(
        frame,
        columns[1],
        "CAPTURES",
        &format!("{captures} in view"),
        AMBER,
    );
    metric(
        frame,
        columns[2],
        "VAULT",
        &paths.artifacts.display().to_string(),
        INK,
    );
}

fn metric(frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, value: &str, color: Color) {
    frame.render_widget(
        Paragraph::new(value)
            .style(Style::default().fg(INK))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(Span::styled(
                        format!(" {title} "),
                        Style::default().fg(color).add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(MUTED)),
            ),
        area,
    );
}

fn render_events(frame: &mut ratatui::Frame<'_>, area: Rect, events: &[PerceptionEvent]) {
    let items = if events.is_empty() {
        vec![ListItem::new(Line::styled(
            "No perception events yet.",
            Style::default().fg(MUTED),
        ))]
    } else {
        events
            .iter()
            .map(|event| {
                let dimensions = event
                    .dimensions
                    .map(|value| format!("{}×{}", value[0], value[1]))
                    .unwrap_or_else(|| "—".into());
                let hash = event
                    .sanitized_sha256
                    .get(..10)
                    .unwrap_or(&event.sanitized_sha256);
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("{} ", event.observed_at.format("%H:%M:%S")),
                        Style::default().fg(MUTED),
                    ),
                    Span::styled(
                        format!("{:?} ", event.kind).to_uppercase(),
                        Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(format!("{dimensions:<12} "), Style::default().fg(INK)),
                    Span::styled(format!("sha256:{hash} "), Style::default().fg(AMBER)),
                    Span::raw(&event.source),
                ]))
            })
            .collect()
    };
    frame.render_widget(
        List::new(items).block(
            Block::default()
                .title(" PERCEPTION LEDGER ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(MUTED)),
        ),
        area,
    );
}

fn render_footer(frame: &mut ratatui::Frame<'_>, area: Rect, message: &str) {
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(message, Style::default().fg(INK)),
            Line::from(vec![
                Span::styled(
                    "[c]",
                    Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
                ),
                Span::raw(" capture  "),
                Span::styled(
                    "[r]",
                    Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
                ),
                Span::raw(" refresh  "),
                Span::styled(
                    "[q]",
                    Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
                ),
                Span::raw(" quit"),
            ]),
        ])
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(TEAL)),
        ),
        area,
    );
}

/// The centered modal that shows the capture, its text, and its provenance.
fn render_overlay(frame: &mut ratatui::Frame<'_>, overlay: &mut Overlay) {
    let area = overlay_area(frame.area());
    let block = Block::default()
        .title(Span::styled(
            " CAPTURE ",
            Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
        ))
        .title_bottom(Span::styled(
            " esc close  ·  ↑ ↓ scroll text ",
            Style::default().fg(MUTED),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(TEAL));
    let inner = block.inner(area);

    frame.render_widget(Clear, area);
    frame.render_widget(block, area);

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(6), Constraint::Length(9)])
        .split(inner);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(rows[0]);

    render_view(frame, top[0], overlay);
    render_recognized_text(frame, top[1], overlay);
    render_provenance(frame, rows[1], &overlay.event);
}

/// The capture preview.
///
/// A terminal that can display images paints the sanitized PNG into the
/// panel. Every other terminal gets the deterministic half-block raster, so
/// the panel is never blank.
fn render_view(frame: &mut ratatui::Frame<'_>, area: Rect, overlay: &mut Overlay) {
    let block = Block::default()
        .title(Span::styled(
            " VIEW ",
            Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(MUTED));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if overlay.kitty {
        overlay.view_rect = Some(inner);
        return;
    }
    overlay.view_rect = None;
    render_raster(frame, inner, overlay);
}

/// The capture as a half-block cell raster, centered and aspect-preserved.
fn render_raster(frame: &mut ratatui::Frame<'_>, area: Rect, overlay: &mut Overlay) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let source_width = overlay.image.width();
    let source_height = overlay.image.height();
    if source_width == 0 || source_height == 0 {
        return;
    }

    // A terminal cell is about twice as tall as it is wide, so a source that
    // is `w` by `h` needs `2 * w / h` cells per row to keep its shape.
    let cells_per_row = 2.0 * f64::from(source_width) / f64::from(source_height);
    let max_cols = area.width;
    let max_rows = area.height;
    let cols = (f64::from(max_rows) * cells_per_row) as u16;
    let cols = cols.clamp(1, max_cols);
    let rows = (f64::from(cols) / cells_per_row) as u16;
    let rows = rows.clamp(1, max_rows);

    let Some(thumbnail) = overlay.thumbnail(cols, rows) else {
        return;
    };

    let mut lines: Vec<Line<'static>> = Vec::with_capacity(usize::from(rows));
    for row in 0..rows {
        let mut spans = Vec::with_capacity(usize::from(cols));
        for col in 0..cols {
            let Some(cell) = thumbnail.cell(col, row) else {
                continue;
            };
            spans.push(Span::styled(
                "▀",
                Style::default()
                    .fg(Color::Rgb(
                        cell.foreground.red,
                        cell.foreground.green,
                        cell.foreground.blue,
                    ))
                    .bg(Color::Rgb(
                        cell.background.red,
                        cell.background.green,
                        cell.background.blue,
                    )),
            ));
        }
        lines.push(Line::from(spans));
    }

    frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), area);
}

/// The recognized text. It is held in memory only and never persisted.
fn render_recognized_text(frame: &mut ratatui::Frame<'_>, area: Rect, overlay: &Overlay) {
    let title = format!(" TEXT  {} observation(s) ", overlay.ocr_lines.len());
    let body: Vec<Line<'static>> = if overlay.ocr_lines.is_empty() {
        vec![Line::styled(
            "No text was recognized in this capture.",
            Style::default().fg(MUTED),
        )]
    } else {
        overlay
            .ocr_lines
            .iter()
            .map(|line| Line::styled(line.clone(), Style::default().fg(INK)))
            .collect()
    };

    frame.render_widget(
        Paragraph::new(body)
            .style(Style::default().fg(INK))
            .wrap(Wrap { trim: false })
            .scroll((overlay.scroll, 0))
            .block(
                Block::default()
                    .title(Span::styled(
                        title,
                        Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(MUTED)),
            ),
        area,
    );
}

/// The provenance identity of the capture, without OCR plaintext.
fn render_provenance(frame: &mut ratatui::Frame<'_>, area: Rect, event: &PerceptionEvent) {
    let dimensions = event
        .dimensions
        .map(|value| format!("{}×{}", value[0], value[1]))
        .unwrap_or_else(|| "unknown".into());
    let retention = match event.artifact_path.as_deref() {
        Some(path) => match Path::new(path).file_name() {
            Some(name) => format!("retained · {}", name.to_string_lossy()),
            None => "retained".into(),
        },
        None => "not retained".into(),
    };
    let ocr = match event.ocr.as_ref() {
        Some(summary) => format!(
            "{} observation(s) · plaintext not persisted",
            summary.line_count
        ),
        None => "not run".into(),
    };

    let rows = vec![
        field("display", &event.source, TEAL),
        field(
            "captured",
            &event
                .observed_at
                .format("%Y-%m-%d %H:%M:%S UTC")
                .to_string(),
            INK,
        ),
        field("dimensions", &dimensions, INK),
        field("source", &fingerprint(&event.source_sha256), AMBER),
        field("sanitized", &fingerprint(&event.sanitized_sha256), AMBER),
        field("retention", &retention, INK),
        field("ocr", &ocr, MUTED),
    ];

    frame.render_widget(
        Paragraph::new(rows)
            .style(Style::default().fg(INK))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(Span::styled(
                        " PROVENANCE ",
                        Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(MUTED)),
            ),
        area,
    );
}

fn field(label: &str, value: &str, color: Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{label:<11}"),
            Style::default().fg(MUTED).add_modifier(Modifier::BOLD),
        ),
        Span::styled(value.to_string(), Style::default().fg(color)),
    ])
}

/// A short, recognizable fingerprint of a full digest.
///
/// The overlay is a glanceable surface, so it shows enough of each digest to
/// identify it. The complete digest stays in the ledger and in `--json` output.
fn fingerprint(digest: &str) -> String {
    const SHOWN: usize = 40;
    if digest.len() <= SHOWN {
        return digest.to_string();
    }
    format!("sha256:{}…", &digest[..SHOWN])
}

/// A centered modal that leaves a visible margin around the dashboard.
fn overlay_area(area: Rect) -> Rect {
    let width = (area.width.saturating_mul(96) / 100).clamp(40, area.width);
    let height = (area.height.saturating_mul(92) / 100).clamp(16, area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}
