//! The capture overlay.
//!
//! The overlay shows the sanitized picture, the text that was read out of it,
//! and the identity of the capture. The text lives only here: it is never
//! written to the ledger and never leaves the process.

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::surface::{self, Detail};
use crate::tui::app::Overlay;
use crate::ui::{theme, widgets};

/// Draw the overlay over the dashboard.
pub fn draw(frame: &mut ratatui::Frame<'_>, overlay: &mut Overlay) {
    let area = overlay_area(frame.area());

    // The scrim. A modal that floats on a torn edge of a table looks like a
    // mistake; a modal that floats on black looks deliberate. The dashboard
    // is cleared, not just recoloured, so nothing of it shows through.
    frame.render_widget(ratatui::widgets::Clear, frame.area());
    frame.render_widget(
        ratatui::widgets::Block::default().style(Style::default().bg(theme::GROUND)),
        frame.area(),
    );

    let block = widgets::panel("CAPTURE", true).title_bottom(Span::styled(
        " esc close  ·  ↑ ↓ scroll text ",
        theme::label(),
    ));
    let inner = block.inner(area);

    frame.render_widget(block, area);

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    // A margin inside the frame, so the panels do not touch the border.
    let inner = Rect {
        x: inner.x + 1,
        y: inner.y + 1,
        width: inner.width.saturating_sub(2),
        height: inner.height.saturating_sub(1),
    };
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(6), Constraint::Length(9)])
        .split(inner);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(44),
            Constraint::Length(1),
            Constraint::Min(12),
        ])
        .split(rows[0]);

    draw_view(frame, top[0], overlay);
    draw_text(frame, top[2], overlay);
    draw_detail(frame, rows[1], &overlay.event);
}

/// The picture.
///
/// A terminal that can display images paints the sanitized PNG into the
/// panel. Every other terminal gets the deterministic half-block raster, so
/// the panel is never blank.
fn draw_view(frame: &mut ratatui::Frame<'_>, area: Rect, overlay: &mut Overlay) {
    let block = widgets::panel("VIEW", false);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height == 0 || inner.width == 0 {
        overlay.image_rect = None;
        return;
    }

    if overlay.graphic.protocol().is_image() {
        // The terminal will draw the picture over these cells.
        overlay.image_rect = Some(inner);
        return;
    }

    overlay.image_rect = None;
    draw_raster(frame, inner, overlay);
}

/// The capture as a half-block cell raster, centred and aspect-preserved.
fn draw_raster(frame: &mut ratatui::Frame<'_>, area: Rect, overlay: &mut Overlay) {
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
                    .fg(ratatui::style::Color::Rgb(
                        cell.foreground.red,
                        cell.foreground.green,
                        cell.foreground.blue,
                    ))
                    .bg(ratatui::style::Color::Rgb(
                        cell.background.red,
                        cell.background.green,
                        cell.background.blue,
                    )),
            ));
        }
        lines.push(Line::from(spans));
    }

    frame.render_widget(
        Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center),
        area,
    );
}

/// The recognized text.
///
/// It is held in memory only and never persisted.
fn draw_text(frame: &mut ratatui::Frame<'_>, area: Rect, overlay: &Overlay) {
    let title = if overlay.text.is_empty() {
        " TEXT ".to_string()
    } else {
        format!(
            " TEXT  {} line{} ",
            overlay.text.len(),
            if overlay.text.len() == 1 { "" } else { "s" }
        )
    };

    let body: Vec<Line<'static>> = if overlay.text.is_empty() {
        vec![Line::from(Span::styled(
            "No text was recognized in this capture.",
            theme::label(),
        ))]
    } else {
        overlay
            .text
            .iter()
            .map(|line| Line::from(Span::styled(line.clone(), theme::body())))
            .collect()
    };

    frame.render_widget(
        Paragraph::new(body)
            .style(theme::body())
            .wrap(ratatui::widgets::Wrap { trim: false })
            .scroll((overlay.scroll, 0))
            .block(
                widgets::panel(&title, false)
                    .title_bottom(Span::styled(" in memory only ", theme::label())),
            ),
        area,
    );
}

/// The identity of the capture.
fn draw_detail(frame: &mut ratatui::Frame<'_>, area: Rect, event: &crate::model::PerceptionEvent) {
    let detail: Detail = surface::detail(event);
    let rows = vec![
        field("subject", &detail.subject),
        field("observed", &detail.observed),
        field("size", &detail.size),
        field("identity", &detail.identity),
        field("retention", &detail.retention),
        field("text", &detail.text),
    ];

    frame.render_widget(
        Paragraph::new(rows)
            .style(theme::body())
            .wrap(ratatui::widgets::Wrap { trim: true })
            .block(widgets::panel("PROVENANCE", false)),
        area,
    );
}

/// One labelled value.
fn field(label: &str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{label:<10}"),
            theme::label().add_modifier(Modifier::BOLD),
        ),
        Span::styled(value.to_string(), theme::body()),
    ])
}

/// A centred modal that leaves a visible margin around the dashboard.
fn overlay_area(area: Rect) -> Rect {
    let width = fit(area.width, 92, 40);
    let height = fit(area.height, 88, 16);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

/// A size that is a percentage of the space, but never smaller than the
/// minimum unless the space itself is smaller than the minimum.
fn fit(available: u16, percent: u16, minimum: u16) -> u16 {
    if available <= minimum {
        return available;
    }
    (available.saturating_mul(percent) / 100).clamp(minimum, available)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlay_leaves_a_margin() {
        let area = Rect::new(0, 0, 100, 40);
        let modal = overlay_area(area);
        assert!(modal.x > 0);
        assert!(modal.y > 0);
        assert!(modal.width < area.width);
        assert!(modal.height < area.height);
    }

    #[test]
    fn the_overlay_fits_a_small_terminal() {
        let area = Rect::new(0, 0, 30, 12);
        let modal = overlay_area(area);
        assert!(modal.width <= area.width);
        assert!(modal.height <= area.height);
        assert!(modal.x + modal.width <= area.width);
    }

    #[test]
    fn the_overlay_never_leaves_its_area() {
        let area = Rect::new(5, 5, 10, 10);
        let modal = overlay_area(area);
        assert!(modal.x >= area.x);
        assert!(modal.y >= area.y);
        assert!(modal.x + modal.width <= area.x + area.width);
        assert!(modal.y + modal.height <= area.y + area.height);
    }
}
