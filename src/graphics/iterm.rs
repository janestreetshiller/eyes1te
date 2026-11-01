//! The iTerm2 inline image protocol.
//!
//! Wire shape: `ESC ] 1337 ; File=<key>=<value>;… : <base64 payload> BEL`
//!
//! The iTerm2 protocol draws the image into the cell grid and moves the
//! cursor below it. It has no placement handle, so redrawing after a resize
//! means sending the image again.

/// The start of the image sequence.
const OSC_START: &str = "\x1b]1337;File=";

/// The end of the image sequence.
const OSC_END: &str = "\x07";

/// Encode a PNG for inline display.
///
/// `columns` and `rows` are the size of the cell area the image should
/// occupy. The aspect ratio is preserved, so the image is centred inside
/// that area by the terminal.
pub fn encode(png: &[u8], columns: u16, rows: u16) -> String {
    let payload = crate::graphics::base64::encode(png);
    format!(
        "{OSC_START}inline=1;size={};width={};height={};preserveAspectRatio=1:{payload}{OSC_END}",
        png.len(),
        columns,
        rows
    )
}

/// Encode a PNG for inline display at an exact pixel size.
///
/// Some terminals treat the width and height as a hint rather than a
/// constraint, so the pixel form is only used when the caller already knows
/// the cell size.
pub fn encode_pixels(png: &[u8], pixel_width: u32, pixel_height: u32) -> String {
    let payload = crate::graphics::base64::encode(png);
    format!(
        "{OSC_START}inline=1;size={};width={}px;height={}px;preserveAspectRatio=1:{payload}{OSC_END}",
        png.len(),
        pixel_width,
        pixel_height
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sequence_carries_the_payload_and_the_cell_grid() {
        let sequence = encode(b"foo", 40, 12);
        assert!(sequence.starts_with("\x1b]1337;File="));
        assert!(sequence.ends_with("\x07"));
        assert!(sequence.contains("inline=1"));
        assert!(sequence.contains("width=40"));
        assert!(sequence.contains("height=12"));
        assert!(sequence.contains("Zm9v"));
    }

    #[test]
    fn the_sequence_reports_the_payload_size() {
        let sequence = encode(b"foo", 1, 1);
        assert!(sequence.contains("size=3"));
    }

    #[test]
    fn the_sequence_preserves_the_aspect_ratio() {
        assert!(encode(b"foo", 1, 1).contains("preserveAspectRatio=1"));
    }

    #[test]
    fn the_pixel_form_marks_its_units() {
        let sequence = encode_pixels(b"foo", 320, 200);
        assert!(sequence.contains("width=320px"));
        assert!(sequence.contains("height=200px"));
    }

    #[test]
    fn an_empty_payload_still_produces_a_valid_sequence() {
        let sequence = encode(b"", 10, 10);
        assert!(sequence.contains("size=0"));
        assert!(sequence.ends_with("\x07"));
    }
}
