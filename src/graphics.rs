//! Terminal graphics support for the capture overlay.
//!
//! Kitty's graphics protocol can display the sanitized PNG itself, so the
//! preview stays legible instead of collapsing into a cell raster. Terminals
//! without the protocol fall back to the deterministic half-block raster, so
//! a capture is never reduced to a blank panel.

/// How many hex characters of a digest the overlay shows.
pub const ID_WIDTH: u16 = 40;

/// The image id used for the preview in the current kitty session.
const IMAGE_ID: u32 = 1;

/// True when the terminal can display images through Kitty's protocol.
pub fn kitty_supported() -> bool {
    std::env::var("TERM").is_ok_and(|term| term == "xterm-kitty")
        || std::env::var("KITTY_WINDOW_ID").is_ok()
}

/// Move the cursor to a cell so that a graphic can be anchored there.
pub fn move_to(row: u16, column: u16) -> String {
    format!("\x1b[{};{}H", row + 1, column + 1)
}

/// Transmit a PNG and display it, scaled into a cell grid.
///
/// `f=100` selects PNG, `a=T` transmits and displays, and `C=1` keeps the
/// cursor where it is so the dashboard underneath is not disturbed. The
/// payload is sent in chunks because a full-resolution capture is far larger
/// than a single escape sequence should carry.
pub fn kitty_transmit(png: &[u8], columns: u16, rows: u16) -> String {
    const CHUNK: usize = 4096;
    let payload = base64(png);
    let chunks: Vec<&str> = if payload.is_empty() {
        Vec::new()
    } else {
        payload
            .as_bytes()
            .chunks(CHUNK)
            .map(|chunk| std::str::from_utf8(chunk).unwrap_or_default())
            .collect()
    };

    let mut sequence = String::new();
    for (index, chunk) in chunks.iter().enumerate() {
        let more = u8::from(index + 1 < chunks.len());
        if index == 0 {
            sequence.push_str(&format!(
                "\x1b_Ga=T,f=100,i={IMAGE_ID},C=1,c={columns},r={rows},m={more};{chunk}\x1b\\"
            ));
        } else {
            sequence.push_str(&format!("\x1b_Gm={more};{chunk}\x1b\\"));
        }
    }
    if chunks.is_empty() {
        sequence.push_str(&format!(
            "\x1b_Ga=T,f=100,i={IMAGE_ID},C=1,c={columns},r={rows};{}\x1b\\",
            payload
        ));
    }
    sequence
}

/// Display an already transmitted image again, which is how a resized panel
/// is refreshed without resending the payload.
pub fn kitty_place(columns: u16, rows: u16) -> String {
    format!("\x1b_Ga=p,i={IMAGE_ID},C=1,c={columns},r={rows}\x1b\\")
}

/// Delete the transmitted image so it does not outlive the overlay.
pub fn kitty_delete() -> String {
    format!("\x1b_Ga=d,d=I,i={IMAGE_ID}\x1b\\")
}

/// Standard base64 with padding.
fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let first = u32::from(chunk[0]);
        let second = u32::from(chunk.get(1).copied().unwrap_or(0));
        let third = u32::from(chunk.get(2).copied().unwrap_or(0));
        let triple = (first << 16) | (second << 8) | third;
        encoded.push(char::from(ALPHABET[(triple >> 18) as usize & 63]));
        encoded.push(char::from(ALPHABET[(triple >> 12) as usize & 63]));
        encoded.push(if chunk.len() > 1 {
            char::from(ALPHABET[(triple >> 6) as usize & 63])
        } else {
            '='
        });
        encoded.push(if chunk.len() > 2 {
            char::from(ALPHABET[triple as usize & 63])
        } else {
            '='
        });
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_known_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foob"), "Zm9vYg==");
        assert_eq!(base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn base64_handles_every_padding_length() {
        assert_eq!(base64(b"\x00"), "AA==");
        assert_eq!(base64(b"\x00\x00"), "AAA=");
        assert_eq!(base64(b"\x00\x00\x00"), "AAAA");
    }

    #[test]
    fn transmit_carries_the_payload_and_the_cell_grid() {
        let sequence = kitty_transmit(b"foo", 40, 12);
        assert!(sequence.starts_with("\x1b_Ga=T,f=100,i=1,C=1,c=40,r=12,m=0;"));
        assert!(sequence.ends_with("\x1b\\"));
        assert!(sequence.contains("Zm9v"));
    }

    #[test]
    fn transmit_splits_large_payloads_into_chunks() {
        let payload = vec![0u8; 12_000];
        let sequence = kitty_transmit(&payload, 10, 4);
        assert!(sequence.contains(",m=1;"));
        assert!(sequence.contains("\x1b_Gm=0;"));
        assert!(sequence.ends_with("\x1b\\"));
    }

    #[test]
    fn place_reuses_the_transmitted_image() {
        let sequence = kitty_place(10, 4);
        assert_eq!(sequence, "\x1b_Ga=p,i=1,C=1,c=10,r=4\x1b\\");
        assert!(!sequence.contains(';'));
    }

    #[test]
    fn delete_targets_only_the_overlay_image() {
        assert_eq!(kitty_delete(), "\x1b_Ga=d,d=I,i=1\x1b\\");
    }

    #[test]
    fn move_to_is_one_based() {
        assert_eq!(move_to(0, 0), "\x1b[1;1H");
        assert_eq!(move_to(4, 9), "\x1b[5;10H");
    }
}
