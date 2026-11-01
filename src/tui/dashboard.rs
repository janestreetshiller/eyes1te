//! The dashboard: the surface an operator looks at between captures.

use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Row, Table};

use crate::surface::Outcome;
use crate::tui::app::App;
use crate::ui::{theme, widgets, wordmark};

/// The tagline under the wordmark.
const TAGLINE: &str = "PRIVATE VISUAL INSPECTION  ·  ON-DEVICE PROVENANCE";

/// Draw the whole dashboard.
pub fn draw(frame: &mut ratatui::Frame<'_>, app: &App) {
    let area = frame.area();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(1),
            Constraint::Length(5),
            Constraint::Min(6),
            Constraint::Length(3),
        ])
        .split(area);

    draw_header(frame, rows[0]);
    draw_status(frame, rows[1], app);
    draw_tiles(frame, rows[2], app);
    draw_ledger(frame, rows[3], app);
    draw_footer(frame, rows[4], app);
}

/// The wordmark and the tagline.
fn draw_header(frame: &mut ratatui::Frame<'_>, area: Rect) {
    if area.height == 0 {
        return;
    }

    let mut lines = if usize::from(area.width) >= usize::from(wordmark::width()) + 2 {
        wordmark::wordmark()
    } else {
        // Too narrow for the mark. The name still has to be there.
        vec![
            Line::from(Span::styled(
                "EYES1TE",
                Style::default()
                    .fg(theme::IVORY)
                    .add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
        ]
    };
    lines.push(Line::from(Span::styled(TAGLINE, theme::label())).alignment(Alignment::Center));
    lines.push(mark_rule(area.width));

    let height = u16::try_from(lines.len()).unwrap_or(area.height);
    let paragraph_area = Rect {
        height: height.min(area.height),
        ..area
    };
    frame.render_widget(ratatui::widgets::Paragraph::new(lines), paragraph_area);
}

/// The short rule that closes the lockup.
fn mark_rule(width: u16) -> Line<'static> {
    const LENGTH: u16 = 28;
    let length = LENGTH.min(width);
    let left = width.saturating_sub(length) / 2;
    let mut spans = vec![Span::raw(" ".repeat(usize::from(left)))];
    spans.push(Span::styled(
        "\u{2500}".repeat(usize::from(length)),
        Style::default().fg(theme::ACCENT),
    ));
    Line::from(spans)
}

/// The strip that says what the interface is doing right now.
fn draw_status(frame: &mut ratatui::Frame<'_>, area: Rect, app: &App) {
    if area.height == 0 {
        return;
    }
    let state = match &app.failure {
        Some(_) => widgets::badge("●", "ATTENTION", theme::EMBER),
        None => widgets::badge("●", "READY", theme::OK),
    };
    let protocol = Span::styled(
        format!(" {} ", app.protocol.label()),
        Style::default()
            .fg(theme::INK)
            .bg(theme::SURFACE_RAISED)
            .add_modifier(Modifier::BOLD),
    );

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(20), Constraint::Length(34)])
        .split(area);

    let left = Line::from(vec![state, Span::raw("  "), protocol]);
    frame.render_widget(
        ratatui::widgets::Paragraph::new(left).style(theme::status_bar()),
        columns[0],
    );

    let clock = widgets::right(&chrono::Utc::now().format("%H:%M:%S").to_string());
    let count = widgets::right(&format!(
        "{} observation{}",
        app.len(),
        if app.len() == 1 { "" } else { "s" }
    ));
    let right = Line::from(vec![count, Span::raw("   "), clock]);
    frame.render_widget(
        ratatui::widgets::Paragraph::new(right)
            .style(theme::status_bar())
            .alignment(Alignment::Right),
        columns[1],
    );
}

/// The three tiles across the top.
fn draw_tiles(frame: &mut ratatui::Frame<'_>, area: Rect, app: &App) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ])
        .split(area);

    let ledger = widgets::StatTile::new(
        "LEDGER",
        format!(
            "{} observation{}",
            app.len(),
            if app.len() == 1 { "" } else { "s" }
        ),
        "most recent first",
        theme::ACCENT,
    )
    .with_spark(crate::surface::activity(
        &app.events,
        12,
        chrono::Utc::now(),
    ));
    frame.render_widget(ledger, columns[0]);

    let captures = widgets::StatTile::new(
        "CAPTURES",
        format!("{} in view", app.captures()),
        "captured on demand",
        theme::EMBER,
    );
    frame.render_widget(captures, columns[1]);

    let vault = widgets::StatTile::new(
        "VAULT",
        crate::surface::vault_label(),
        crate::surface::vault_caption(),
        theme::INFO,
    );
    frame.render_widget(vault, columns[2]);
}

/// The ledger of observations.
fn draw_ledger(frame: &mut ratatui::Frame<'_>, area: Rect, app: &App) {
    let header = Row::new(vec![
        Cell::from("TIME"),
        Cell::from("KIND"),
        Cell::from("SIZE"),
        Cell::from("IDENTITY"),
        Cell::from("SUBJECT"),
        Cell::from("STATE"),
    ])
    .style(
        Style::default()
            .fg(theme::ACCENT)
            .add_modifier(Modifier::BOLD),
    );

    let rows: Vec<Row> = app
        .cards
        .iter()
        .map(|card| {
            let mut subject = card.subject.clone();
            for note in &card.notes {
                subject.push_str(" · ");
                subject.push_str(note);
            }
            let state_color = outcome_color(card.outcome);
            Row::new(vec![
                Cell::from(card.time.clone()),
                Cell::from(Span::styled(
                    card.observation.label(),
                    Style::default()
                        .fg(theme::ACCENT)
                        .add_modifier(Modifier::BOLD),
                )),
                Cell::from(card.dimensions.clone()),
                Cell::from(Span::styled(
                    card.identity.clone(),
                    Style::default().fg(theme::EMBER),
                )),
                Cell::from(subject),
                Cell::from(Span::styled(
                    format!("{} {}", card.outcome.glyph(), card.outcome.label()),
                    Style::default()
                        .fg(state_color)
                        .add_modifier(Modifier::BOLD),
                )),
            ])
        })
        .collect();

    let widths = [
        Constraint::Length(7),
        Constraint::Length(9),
        Constraint::Length(12),
        Constraint::Length(13),
        Constraint::Min(12),
        Constraint::Length(9),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            widgets::panel("PERCEPTION LEDGER", true)
                // The table is recessed: it holds a lot of rows, and a raised
                // surface would make them harder to read.
                .style(Style::default().bg(theme::SURFACE_SUNK))
                .title_bottom(Span::styled(" newest first ", theme::label())),
        )
        .row_highlight_style(
            Style::default()
                .fg(theme::IVORY)
                .bg(theme::SELECTION)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(Span::styled("▸ ", theme::accent_line()));

    let mut state = ratatui::widgets::TableState::default();
    if !app.cards.is_empty() {
        state.select(Some(app.selected.min(app.cards.len() - 1)));
    }
    frame.render_stateful_widget(table, area, &mut state);
}

/// The message and the keys.
fn draw_footer(frame: &mut ratatui::Frame<'_>, area: Rect, app: &App) {
    let block = ratatui::widgets::Block::default()
        .borders(ratatui::widgets::Borders::TOP)
        .border_style(Style::default().fg(theme::HAIRLINE))
        .style(Style::default().bg(theme::SURFACE));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.height == 0 {
        return;
    }

    let message = Line::from(Span::styled(
        app.message.clone(),
        if app.failure.is_some() {
            Style::default().fg(theme::EMBER)
        } else {
            theme::body()
        },
    ));

    let mut keys: Vec<Span<'static>> = Vec::new();
    let bindings: [(&str, &str); 6] = [
        ("c", "capture"),
        ("r", "refresh"),
        ("↑↓", "select"),
        ("⏎", "open"),
        ("?", "keys"),
        ("q", "quit"),
    ];
    for (index, (key, description)) in bindings.iter().enumerate() {
        if index > 0 {
            keys.push(widgets::hint("   "));
        }
        keys.push(widgets::keycap(key));
        keys.push(widgets::hint(&format!(" {description}")));
    }

    let lines = vec![message, Line::from(keys)];
    frame.render_widget(ratatui::widgets::Paragraph::new(lines), inner);
}

/// The key sheet, drawn over the dashboard.
pub fn draw_help(frame: &mut ratatui::Frame<'_>, area: Rect) {
    let popup = Rect {
        x: area.x + (area.width.saturating_sub(52) / 2),
        y: area.y + (area.height.saturating_sub(14) / 2),
        width: 52.min(area.width),
        height: 14.min(area.height),
    };
    frame.render_widget(ratatui::widgets::Clear, popup);

    let rows = vec![
        ("c", "capture the first display"),
        ("r", "refresh the ledger"),
        ("↑ ↓  j k", "move the selection"),
        ("⏎", "open the selected observation"),
        ("esc", "close the overlay"),
        ("↑ ↓  j k", "scroll the recognized text"),
        ("pgup pgdn", "scroll ten lines at a time"),
        ("?", "close this sheet"),
        ("q", "quit"),
    ];

    let mut lines = vec![Line::from(Span::styled(
        "Everything the terminal does",
        theme::title(),
    ))];
    for (key, description) in rows {
        lines.push(Line::from(vec![
            Span::styled(format!(" {key:>10} "), theme::keycap()),
            Span::styled(format!("  {description}"), theme::body()),
        ]));
    }

    frame.render_widget(
        ratatui::widgets::Paragraph::new(lines).block(
            widgets::panel("KEYS", true).title_bottom(Span::styled(" esc close ", theme::label())),
        ),
        popup,
    );
}

/// The state colour for an outcome.
///
/// A refusal is a caution, so it is amber. The hot ember stays reserved for
/// the accent.
pub fn outcome_color(outcome: Outcome) -> ratatui::style::Color {
    if outcome.is_accepted() {
        theme::OK
    } else {
        theme::WARN
    }
}
