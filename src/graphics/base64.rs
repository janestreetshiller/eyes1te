//! Base64, the way the graphics protocols want it.
//!
//! The Kitty and iTerm2 protocols both carry their payload as standard
//! base64 with padding. This is the same encoder that already shipped in
//! eyes1te, moved so that every protocol shares one implementation and one
//! set of known-answer tests.

/// Standard base64 with padding.
pub fn encode(data: &[u8]) -> String {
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
        assert_eq!(encode(b""), "");
        assert_eq!(encode(b"f"), "Zg==");
        assert_eq!(encode(b"fo"), "Zm8=");
        assert_eq!(encode(b"foo"), "Zm9v");
        assert_eq!(encode(b"foob"), "Zm9vYg==");
        assert_eq!(encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn base64_handles_every_padding_length() {
        assert_eq!(encode(b"\x00"), "AA==");
        assert_eq!(encode(b"\x00\x00"), "AAA=");
        assert_eq!(encode(b"\x00\x00\x00"), "AAAA");
    }

    #[test]
    fn base64_never_emits_a_line_break() {
        let payload = vec![0u8; 3_000];
        let encoded = encode(&payload);
        assert!(!encoded.contains('\n'));
        assert_eq!(encoded.len(), 4_000);
    }
}
