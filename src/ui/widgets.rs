//! The reusable pieces of the eyes1te surface.
//!
//! Everything here is deliberately small and composable. A panel is a panel, a
//! metric card is a metric card, and neither of them knows anything about
//! eyes1te. The screens in `crate::tui` decide what the pieces mean.
//!
//! The level meter uses the eight-step block ramp from the termin8 meter
//! panel, which reads cleanly at one character per sample.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Widget};

use crate::ui::theme;

/// The eight-step ramp used by the level meter.
const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// A rounded panel with a quiet border.
///
/// A focused panel gets the strong border so the operator always knows where
/// the keyboard is pointed.
pub fn panel(title: &str, focused: bool) -> Block<'static> {
    let style = if focused {
        theme::title()
    } else {
        theme::title_quiet()
    };
    panel_with_style(title, style, focused)
}

/// A rounded panel whose title carries its own style.
pub fn panel_with_style(title: &str, title_style: Style, focused: bool) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme::panel_border(focused))
        .style(Style::default().bg(theme::SURFACE))
        .title_top(Span::styled(format!(" {title} "), title_style))
}

/// A metric card: a label, a value, and a line of supporting text.
pub struct StatTile {
    /// The name of the measurement.
    pub label: &'static str,
    /// The measurement itself.
    pub value: String,
    /// A quiet line that explains the measurement.
    pub caption: String,
    /// The color of the label.
    pub accent: Color,
    /// An optional activity meter, drawn under the caption.
    pub spark: Option<Vec<u64>>,
}

impl StatTile {
    /// Build a card.
    pub fn new(
        label: &'static str,
        value: impl Into<String>,
        caption: impl Into<String>,
        accent: Color,
    ) -> Self {
        Self {
            label,
            value: value.into(),
            caption: caption.into(),
            accent,
            spark: None,
        }
    }

    /// Add an activity meter to the card.
    pub fn with_spark(mut self, spark: Vec<u64>) -> Self {
        self.spark = Some(spark);
        self
    }
}

impl Widget for StatTile {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let block = panel_with_style(
            self.label,
            Style::default()
                .fg(self.accent)
                .add_modifier(Modifier::BOLD),
            false,
        );
        let inner = block.inner(area);
        block.render(area, buf);
        if inner.height == 0 || inner.width == 0 {
            return;
        }
        // A card needs air on its sides or the value reads as a caption.
        let inner = Rect {
            x: inner.x + 1,
            width: inner.width.saturating_sub(2),
            ..inner
        };
        if inner.width == 0 {
            return;
        }
        let mut body = vec![
            Line::from(Span::styled(
                self.value,
                Style::default()
                    .fg(theme::IVORY)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(self.caption, theme::label())),
        ];
        if let Some(spark) = &self.spark {
            body.push(meter(spark, inner.width));
        }
        Paragraph::new(body).render(inner, buf);
    }
}
/// A keycap: the raised chip that holds a single key.
pub fn keycap(key: &str) -> Span<'static> {
    Span::styled(format!(" {key} "), theme::keycap())
}

/// The description that sits next to a keycap.
pub fn hint(text: &str) -> Span<'static> {
    Span::styled(text.to_string(), theme::keycap_hint())
}

/// A state marker: a glyph and a word, together.
pub fn badge(glyph: &str, text: &str, color: Color) -> Span<'static> {
    Span::styled(
        format!("{glyph} {text}"),
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )
}

/// A level meter: recent values as a row of blocks.
///
/// The meter scales to the largest value it is given, so a quiet week does
/// not look like a busy one.
pub fn meter(values: &[u64], width: u16) -> Line<'static> {
    if values.is_empty() || width == 0 {
        return Line::default();
    }
    let peak = values.iter().copied().max().unwrap_or(0);
    let take = usize::from(width).min(values.len());
    let start = values.len() - take;
    let spans: Vec<Span<'static>> = values[start..]
        .iter()
        .map(|value| {
            let level = if peak == 0 {
                0
            } else {
                let scaled = (*value as f64 / peak as f64 * (LEVELS.len() - 1) as f64).round();
                scaled as usize
            };
            let glyph = LEVELS[level.min(LEVELS.len() - 1)];
            Span::styled(
                glyph.to_string(),
                Style::default().fg(if level == 0 {
                    theme::INK_FAINT
                } else {
                    theme::ACCENT_DIM
                }),
            )
        })
        .collect();
    Line::from(spans)
}

/// A quiet label, used for timestamps and counters.
pub fn right(text: &str) -> Span<'static> {
    Span::styled(text.to_string(), theme::label())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The visible text of a rendered buffer.
    fn text_of(buffer: &Buffer) -> String {
        buffer.content().iter().map(|cell| cell.symbol()).collect()
    }

    #[test]
    fn a_panel_carries_its_title() {
        let area = Rect::new(0, 0, 20, 3);
        let mut buffer = Buffer::empty(area);
        panel("LEDGER", false).render(area, &mut buffer);
        assert!(text_of(&buffer).contains("LEDGER"));
    }

    #[test]
    fn a_tile_draws_its_value_and_caption() {
        let area = Rect::new(0, 0, 30, 5);
        let mut buffer = Buffer::empty(area);
        let tile = StatTile::new(
            "LEDGER",
            "12 recent events",
            "schema v1 · append-only",
            theme::ACCENT,
        );
        tile.render(area, &mut buffer);
        let rendered = text_of(&buffer);
        assert!(rendered.contains("12 recent events"));
        assert!(rendered.contains("append-only"));
    }

    #[test]
    fn a_tile_survives_a_zero_sized_area() {
        let area = Rect::new(0, 0, 0, 0);
        let mut buffer = Buffer::empty(area);
        let tile = StatTile::new("LEDGER", "12", "schema v1", theme::ACCENT);
        tile.render(area, &mut buffer);
    }

    #[test]
    fn a_tile_survives_an_area_too_short_for_its_content() {
        let area = Rect::new(0, 0, 30, 1);
        let mut buffer = Buffer::empty(area);
        let tile = StatTile::new(
            "LEDGER",
            "12 recent events",
            "schema v1 · append-only",
            theme::ACCENT,
        );
        tile.render(area, &mut buffer);
    }

    #[test]
    fn a_keycap_pads_its_key() {
        assert_eq!(keycap("c").content, " c ");
    }

    #[test]
    fn a_badge_pairs_its_glyph_with_its_text() {
        assert_eq!(badge("●", "ACCEPT", theme::OK).content, "● ACCEPT");
    }

    #[test]
    fn a_meter_scales_to_its_peak() {
        let bar = meter(&[0, 5, 10], 3);
        let text: String = bar.spans.iter().map(|span| span.content.as_ref()).collect();
        assert_eq!(text.chars().count(), 3);
        assert_eq!(text.chars().next(), Some('▁'));
        assert_eq!(text.chars().last(), Some('█'));
    }

    #[test]
    fn a_meter_keeps_only_the_newest_samples() {
        let bar = meter(&[1, 2, 3, 4], 2);
        let text: String = bar.spans.iter().map(|span| span.content.as_ref()).collect();
        assert_eq!(text.chars().count(), 2);
    }

    #[test]
    fn an_empty_meter_renders_nothing() {
        assert!(meter(&[], 8).spans.is_empty());
        assert!(meter(&[1, 2], 0).spans.is_empty());
    }

    #[test]
    fn a_meter_of_zeroes_does_not_divide_by_zero() {
        let bar = meter(&[0, 0, 0], 3);
        let text: String = bar.spans.iter().map(|span| span.content.as_ref()).collect();
        assert_eq!(text.chars().count(), 3);
    }

    #[test]
    fn a_focused_panel_uses_the_strong_border() {
        assert_ne!(theme::panel_border(true).fg, theme::panel_border(false).fg);
    }

    #[test]
    fn a_badge_color_reaches_the_span() {
        let mark = badge("●", "ACCEPT", Color::Red);
        assert_eq!(mark.style.fg, Some(Color::Red));
    }
}
