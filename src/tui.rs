use crate::capture;
use crate::model::PerceptionEvent;
use crate::paths::AppPaths;
use crate::store;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use std::io::{self, Stdout};
use std::time::Duration;

const TEAL: Color = Color::Rgb(90, 220, 200);
const INK: Color = Color::Rgb(215, 225, 235);
const MUTED: Color = Color::Rgb(120, 140, 155);
const AMBER: Color = Color::Rgb(240, 185, 90);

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
    loop {
        terminal.draw(|frame| render(frame, paths, &events, &message))?;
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
            KeyCode::Char('q') | KeyCode::Esc => break,
            KeyCode::Char('r') => {
                events = store::load(paths, Some(12))?;
                message = "Event ledger refreshed.".into();
            }
            KeyCode::Char('c') => {
                message = "Capturing display 0…".into();
                terminal.draw(|frame| render(frame, paths, &events, &message))?;
                match capture::capture_display(paths, 0, false) {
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
                    }
                    Err(error) => message = format!("Capture failed: {error:#}"),
                }
            }
            _ => {}
        }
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
