//! The Ouros visual identity, expressed as terminal colors.
//!
//! The palette is the official Ouros theme kit (`palette/ouros.json`, shipped
//! with the Omarchy theme kit): black ground, oxblood surfaces, bone ink, and
//! the dragon red as the single accent. It is the same identity the Ouros
//! terminal, bar, and website share, so eyes1te reads as part of the family
//! instead of borrowing a generic dark-blue dashboard look.
//!
//! Two rules hold everywhere:
//!
//! * Accent is for signal. Chrome, rules, and inactive labels use dim ink.
//! * Nothing else gets to be red. When red appears, it means something.
//!
//! The contrast helpers are ported from the termin8 theme module so the
//! surface can assert legibility instead of assuming it.

use ratatui::style::{Color, Modifier, Style};

/// The ground the whole application sits on.
pub const GROUND: Color = Color::Rgb(0x00, 0x00, 0x00);
/// A panel sitting on the ground.
pub const SURFACE: Color = Color::Rgb(0x10, 0x07, 0x0a);
/// A card sitting on a panel.
pub const SURFACE_RAISED: Color = Color::Rgb(0x1b, 0x0a, 0x10);
/// A well: recessed content, one step below a card.
pub const SURFACE_SUNK: Color = Color::Rgb(0x08, 0x03, 0x05);
/// A faint divider that separates without announcing itself.
pub const HAIRLINE: Color = Color::Rgb(0x2a, 0x07, 0x0e);
/// The quiet border around a panel.
pub const BORDER: Color = Color::Rgb(0x36, 0x08, 0x0d);
/// The border of the panel that currently owns the keyboard.
pub const BORDER_STRONG: Color = Color::Rgb(0x68, 0x10, 0x20);
/// Primary ink.
pub const INK: Color = Color::Rgb(0xee, 0xed, 0xe7);
/// The brightest ink, reserved for the wordmark and the selected row.
pub const IVORY: Color = Color::Rgb(0xff, 0xf7, 0xdf);
/// Secondary ink for labels and supporting text.
pub const INK_DIM: Color = Color::Rgb(0x97, 0x8e, 0x8f);
/// The ink that disappears into the ground.
pub const INK_FAINT: Color = Color::Rgb(0x5c, 0x54, 0x55);
/// The single accent. Red means something happened.
pub const ACCENT: Color = Color::Rgb(0xd9, 0x43, 0x40);
/// The accent at rest: present, not shouting.
pub const ACCENT_DIM: Color = Color::Rgb(0x8e, 0x2b, 0x29);
/// The hot accent, used sparingly for emphasis.
pub const EMBER: Color = Color::Rgb(0xff, 0x72, 0x57);
/// The fill behind the selected row.
pub const SELECTION: Color = Color::Rgb(0x45, 0x13, 0x1c);
/// A healthy, verified state.
pub const OK: Color = Color::Rgb(0xb5, 0xcf, 0xc5);
/// Something needs attention.
pub const WARN: Color = Color::Rgb(0xff, 0xda, 0x86);
/// Neutral information.
pub const INFO: Color = Color::Rgb(0xbb, 0xc1, 0xce);

/// A panel title: accent, bold, small.
pub fn title() -> Style {
    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
}

/// A panel title on a panel that does not own the keyboard.
pub fn title_quiet() -> Style {
    Style::default().fg(INK_DIM).add_modifier(Modifier::BOLD)
}

/// A field label.
pub fn label() -> Style {
    Style::default().fg(INK_DIM)
}

/// Body copy.
pub fn body() -> Style {
    Style::default().fg(INK)
}

/// The body style of the selected row.
pub fn highlight() -> Style {
    Style::default()
        .fg(IVORY)
        .bg(SELECTION)
        .add_modifier(Modifier::BOLD)
}

/// The border of a panel, focused or not.
pub fn panel_border(focused: bool) -> Style {
    if focused {
        Style::default().fg(BORDER_STRONG)
    } else {
        Style::default().fg(BORDER)
    }
}

/// The status strip along the bottom of the application.
pub fn status_bar() -> Style {
    Style::default().fg(INK_DIM).bg(SURFACE)
}

/// A keycap: a raised chip that holds a single key.
pub fn keycap() -> Style {
    Style::default()
        .fg(ACCENT)
        .bg(SURFACE_RAISED)
        .add_modifier(Modifier::BOLD)
}

/// The mark that points at the selected row.
pub fn accent_line() -> Style {
    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
}

/// The description that sits next to a keycap.
pub fn keycap_hint() -> Style {
    Style::default().fg(INK_DIM)
}

/// A quiet badge: a state marker that is not the focus of attention.
pub fn badge() -> Style {
    Style::default().fg(INK_DIM)
}

/// A truecolor triple, used by the contrast helpers.
pub type Rgb = [u8; 3];

/// Linearize one sRGB channel.
pub fn srgb_to_linear(channel: u8) -> f32 {
    let value = f32::from(channel) / 255.0;
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// The WCAG contrast ratio between two colors.
///
/// Used to assert that a foreground is legible on a background before it
/// ships, rather than discovering it in a screenshot.
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f32 {
    let luminance = |color: Rgb| {
        0.2126 * srgb_to_linear(color[0])
            + 0.7152 * srgb_to_linear(color[1])
            + 0.0722 * srgb_to_linear(color[2])
    };
    let first = luminance(a);
    let second = luminance(b);
    let (light, dark) = if first > second {
        (first, second)
    } else {
        (second, first)
    };
    (light + 0.05) / (dark + 0.05)
}

/// Blend two colors. `t` of zero returns `a`; one returns `b`.
pub fn mix_srgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let blend =
        |left: u8, right: u8| (f32::from(left) * (1.0 - t) + f32::from(right) * t).round() as u8;
    [blend(a[0], b[0]), blend(a[1], b[1]), blend(a[2], b[2])]
}

#[cfg(test)]
mod tests {
    use super::*;

    const INK_RGB: Rgb = [0xee, 0xed, 0xe7];
    const GROUND_RGB: Rgb = [0x00, 0x00, 0x00];
    const DIM_RGB: Rgb = [0x97, 0x8e, 0x8f];
    const SURFACE_RGB: Rgb = [0x10, 0x07, 0x0a];
    const ACCENT_RGB: Rgb = [0xd9, 0x43, 0x40];

    #[test]
    fn primary_ink_is_legible_on_the_ground() {
        assert!(
            contrast_ratio(INK_RGB, GROUND_RGB) >= 4.5,
            "ink on the ground fell below 4.5:1"
        );
    }

    #[test]
    fn primary_ink_is_legible_on_a_panel() {
        assert!(contrast_ratio(INK_RGB, SURFACE_RGB) >= 4.5);
    }

    #[test]
    fn the_accent_is_legible_on_the_ground() {
        assert!(
            contrast_ratio(ACCENT_RGB, GROUND_RGB) >= 4.5,
            "the accent fell below 4.5:1 on the ground"
        );
    }

    #[test]
    fn dim_ink_stays_legible_on_a_panel() {
        assert!(
            contrast_ratio(DIM_RGB, SURFACE_RGB) >= 4.5,
            "dim ink fell below 4.5:1 on a panel"
        );
    }

    #[test]
    fn mixing_endpoints_returns_the_endpoints() {
        assert_eq!(mix_srgb(INK_RGB, ACCENT_RGB, 0.0), INK_RGB);
        assert_eq!(mix_srgb(INK_RGB, ACCENT_RGB, 1.0), ACCENT_RGB);
    }

    #[test]
    fn mixing_the_middle_sits_between_the_endpoints() {
        let middle = mix_srgb([0, 0, 0], [100, 100, 100], 0.5);
        assert_eq!(middle, [50, 50, 50]);
    }

    #[test]
    fn a_lighter_color_has_more_contrast_on_black() {
        let dim = contrast_ratio([0x40, 0x40, 0x40], GROUND_RGB);
        let bright = contrast_ratio([0xe0, 0xe0, 0xe0], GROUND_RGB);
        assert!(bright > dim);
    }

    /// Every foreground that is used on the ground or on a panel has to be
    /// readable. The palette is the one thing that cannot be fixed in a
    /// screenshot, so it is checked here instead.
    #[test]
    fn every_foreground_is_legible_where_it_is_used() {
        const GROUND: Rgb = [0x00, 0x00, 0x00];
        const SURFACE: Rgb = [0x10, 0x07, 0x0a];
        const RAISED: Rgb = [0x1b, 0x0a, 0x10];

        let on_ground: [(Rgb, &str); 5] = [
            (INK_RGB, "ink"),
            ([0xff, 0xf7, 0xdf], "ivory"),
            (DIM_RGB, "dim"),
            (ACCENT_RGB, "accent"),
            ([0xff, 0x72, 0x57], "ember"),
        ];
        for (color, name) in on_ground {
            assert!(
                contrast_ratio(color, GROUND) >= 4.5,
                "{name} fell below 4.5:1 on the ground"
            );
        }

        let on_surface: [(Rgb, &str); 3] =
            [(INK_RGB, "ink"), (DIM_RGB, "dim"), (ACCENT_RGB, "accent")];
        for (color, name) in on_surface {
            assert!(
                contrast_ratio(color, SURFACE) >= 4.5,
                "{name} fell below 4.5:1 on a panel"
            );
        }

        // Text on a raised card and on the selection fill.
        assert!(contrast_ratio(INK_RGB, RAISED) >= 4.5);
        assert!(contrast_ratio([0xff, 0xf7, 0xdf], SELECTION_RGB) >= 4.5);
    }

    const SELECTION_RGB: Rgb = [0x45, 0x13, 0x1c];
}
