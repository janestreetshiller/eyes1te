//! The eyes1te wordmark, drawn in half blocks.
//!
//! A terminal cell carries two vertical pixels, so a wordmark built from `▀`,
//! `▄`, and `█` gets twice the vertical resolution of ordinary text without
//! needing a graphics protocol. That matters: the wordmark has to survive
//! every terminal eyes1te runs in, including the ones that cannot draw a
//! picture at all.
//!
//! The face is five pixels wide and eight pixels tall. The source stores it as
//! a visible pixel bitmap rather than as half-block characters, because
//! U+2580 renders as a hairline in most editors and a literal string of them
//! is impossible to review. The blocks are composed at runtime.

use ratatui::layout::Alignment;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::ui::theme;

/// The letter face, five pixels wide and eight pixels tall.
///
/// The spelling is EYES1TE. `E` appears twice, so it is defined once and
/// referenced twice.
const E: [&str; 8] = [
    "#####", "#....", "#....", "#....", "####.", "#....", "#....", "#####",
];
const Y: [&str; 8] = [
    "#...#", "#...#", "#...#", ".###.", ".###.", "..#..", "..#..", "..#..",
];
const S: [&str; 8] = [
    ".####", "#....", "#....", ".###.", "....#", "....#", "#...#", "####.",
];
const ONE: [&str; 8] = [
    "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", "..#..", ".###.",
];
const T: [&str; 8] = [
    "#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..",
];

/// The letters of the wordmark, in order.
const LETTERS: [&[&str; 8]; 7] = [&E, &Y, &E, &S, &ONE, &T, &E];

/// The blank columns between two letters.
const GAP: usize = 1;

/// The height of the face in pixels.
const FACE_HEIGHT: usize = 8;

/// The width of the face in pixels.
fn face_width() -> usize {
    LETTERS.len() * 5 + LETTERS.len().saturating_sub(1) * GAP
}

/// The width of the wordmark in terminal cells.
pub fn width() -> u16 {
    u16::try_from(face_width()).unwrap_or(u16::MAX)
}

/// The height of the wordmark in terminal cells.
pub fn height() -> u16 {
    u16::try_from(FACE_HEIGHT / 2).unwrap_or(u16::MAX)
}

/// The wordmark as half-block rows, ready to draw.
///
/// The gradient runs from the accent to the hot ember so the mark reads as
/// one object instead of a row of separate glyphs. A single-color palette is
/// accepted too: pass the same color twice.
pub fn lines(start: Color, end: Color) -> Vec<Line<'static>> {
    let pixels = face();
    let rows = FACE_HEIGHT / 2;
    (0..rows)
        .map(|row| {
            let spans: Vec<Span<'static>> = (0..pixels[0].len())
                .map(|column| {
                    let upper = pixels[row * 2][column];
                    let lower = pixels[row * 2 + 1][column];
                    let glyph = match (upper, lower) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        (false, false) => ' ',
                    };
                    Span::styled(
                        glyph.to_string(),
                        Style::default()
                            .fg(blend(
                                start,
                                end,
                                gradient_position(column, pixels[0].len()),
                            ))
                            .add_modifier(Modifier::BOLD),
                    )
                })
                .collect();
            Line::from(spans).alignment(Alignment::Center)
        })
        .collect()
}

/// The wordmark in the application's own colors.
pub fn wordmark() -> Vec<Line<'static>> {
    lines(theme::ACCENT, theme::EMBER)
}

/// Compose the letters into one pixel bitmap.
fn face() -> Vec<Vec<bool>> {
    let mut rows = vec![vec![false; face_width()]; FACE_HEIGHT];
    for (letter_index, letter) in LETTERS.iter().enumerate() {
        let offset = letter_index * (5 + GAP);
        for (row, pixels) in letter.iter().enumerate() {
            for (column, pixel) in pixels.chars().enumerate() {
                rows[row][offset + column] = pixel == '#';
            }
        }
    }
    rows
}

/// Where a column sits in the gradient, from zero to one.
fn gradient_position(index: usize, width: usize) -> f32 {
    if width <= 1 {
        return 0.0;
    }
    index as f32 / (width - 1) as f32
}

/// Blend two colors along the gradient.
fn blend(start: Color, end: Color, t: f32) -> Color {
    let Color::Rgb(sr, sg, sb) = start else {
        return start;
    };
    let Color::Rgb(er, eg, eb) = end else {
        return start;
    };
    let mixed = theme::mix_srgb([sr, sg, sb], [er, eg, eb], t);
    Color::Rgb(mixed[0], mixed[1], mixed[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_the_same_shape() {
        for letter in LETTERS {
            assert_eq!(letter.len(), FACE_HEIGHT);
            for row in letter.iter() {
                assert_eq!(row.chars().count(), 5);
            }
        }
    }

    #[test]
    fn the_mark_is_forty_one_cells_wide() {
        assert_eq!(width(), 41);
    }

    #[test]
    fn the_mark_is_four_cells_tall() {
        assert_eq!(height(), 4);
    }

    #[test]
    fn the_face_has_the_expected_width() {
        assert_eq!(face()[0].len(), 41);
    }

    #[test]
    fn the_letters_are_placed_with_a_gap_between_them() {
        let pixels = face();
        // The gap after the first letter is a blank column.
        assert!(pixels.iter().all(|row| !row[5]));
        assert!(pixels.iter().all(|row| row[0]));
    }

    #[test]
    fn the_mark_renders_one_line_per_half_block_row() {
        assert_eq!(wordmark().len(), usize::from(height()));
    }

    #[test]
    fn every_rendered_cell_is_a_half_block_or_a_space() {
        for line in wordmark() {
            for span in &line.spans {
                let text = span.content.as_ref();
                assert!(matches!(text, "▀" | "▄" | "█" | " "), "unexpected {text:?}");
            }
        }
    }

    #[test]
    fn the_mark_starts_and_ends_with_the_gradient_endpoints() {
        let rendered = wordmark();
        let first = rendered.first().expect("the mark has a first row");
        let last = rendered.last().expect("the mark has a last row");
        let head = first.spans.first().expect("the first cell is styled");
        let tail = last.spans.last().expect("the last cell is styled");
        assert_eq!(head.style.fg, Some(theme::ACCENT));
        assert_eq!(tail.style.fg, Some(theme::EMBER));
    }

    #[test]
    fn the_gradient_runs_from_start_to_end() {
        assert_eq!(gradient_position(0, 11), 0.0);
        assert_eq!(gradient_position(10, 11), 1.0);
    }

    #[test]
    fn a_single_column_gradient_does_not_divide_by_zero() {
        assert_eq!(gradient_position(0, 1), 0.0);
    }
}
