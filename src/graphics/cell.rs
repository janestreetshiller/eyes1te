//! Asking the terminal what it can do.
//!
//! Environment variables are a good first guess but they are not the whole
//! story: a terminal can be reached through a wrapper, a remote shell, or a
//! container, and then the variables describe the machine you are on rather
//! than the window you are looking at. Two queries settle it.
//!
//! * `CSI 16 t` asks for the size of one cell in pixels.
//! * `CSI c` asks the terminal to identify itself, and the answer lists its
//!   capabilities as numbers. Sixel is number 4.
//!
//! Both answers arrive on standard input, so they are read with a deadline.
//! A terminal that does not answer must not be able to stall the interface.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

/// The pixel size of one terminal cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellMetrics {
    /// The width of a cell in pixels.
    pub width: u16,
    /// The height of a cell in pixels.
    pub height: u16,
}

impl CellMetrics {
    /// The size assumed when the terminal will not say.
    ///
    /// Eight by sixteen is what the overwhelming majority of terminals use,
    /// and it is only ever a guess about how much space a picture takes.
    pub const ASSUMED: CellMetrics = CellMetrics {
        width: 8,
        height: 16,
    };

    /// The cell size, or the assumed one when the terminal will not say.
    pub fn or_assumed(metrics: Option<CellMetrics>) -> CellMetrics {
        metrics.unwrap_or(Self::ASSUMED)
    }
}

/// The capabilities a terminal reports when it identifies itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalIdentity {
    /// The terminal reports Sixel support.
    pub sixel: bool,
}

impl TerminalIdentity {
    /// An identity for a terminal that said nothing useful.
    pub fn unknown() -> Self {
        Self { sixel: false }
    }
}

/// Ask the terminal how big one cell is, in pixels.
pub fn query_cell_metrics() -> Option<CellMetrics> {
    let mut output = std::io::stdout();
    if output.write_all(b"\x1b[16t").is_err() || output.flush().is_err() {
        return None;
    }
    let response = read_response(Duration::from_millis(200))?;
    parse_cell_metrics(&response)
}

/// Ask the terminal to identify itself.
pub fn query_identity() -> TerminalIdentity {
    let mut output = std::io::stdout();
    if output.write_all(b"\x1b[c").is_err() || output.flush().is_err() {
        return TerminalIdentity::unknown();
    }
    let Some(response) = read_response(Duration::from_millis(200)) else {
        return TerminalIdentity::unknown();
    };
    TerminalIdentity {
        sixel: reports_sixel(&response),
    }
}

/// Read from standard input until the terminal falls silent.
///
/// The reply is read in chunks rather than a byte at a time, and the read
/// stops after a short silence rather than at a fixed deadline, so a
/// terminal that answers immediately is not waited on. Every byte that
/// arrives is consumed, so a reply that was late does not turn into a
/// stray keystroke later.
fn read_response(deadline: Duration) -> Option<Vec<u8>> {
    const SILENCE: Duration = Duration::from_millis(40);
    const CHUNK: usize = 64;

    let started = Instant::now();
    let mut buffer = Vec::with_capacity(CHUNK);
    let mut stdin = std::io::stdin();
    let mut chunk = [0u8; CHUNK];

    loop {
        let elapsed = started.elapsed();
        if elapsed >= deadline {
            break;
        }
        let wait = SILENCE.min(deadline.saturating_sub(elapsed));
        if !wait_for_input(wait) {
            if !buffer.is_empty() {
                // The terminal has gone quiet. Whatever it sent is what we have.
                break;
            }
            continue;
        }
        match stdin.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => buffer.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }

    if buffer.is_empty() {
        None
    } else {
        Some(buffer)
    }
}

/// Wait for standard input to become readable.
fn wait_for_input(timeout: Duration) -> bool {
    let mut descriptor = libc::pollfd {
        fd: libc::STDIN_FILENO,
        events: libc::POLLIN,
        revents: 0,
    };
    let millis = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
    // SAFETY: `descriptor` is a valid, initialized pollfd for the duration of
    // the call, and the call only reads from it.
    let result = unsafe { libc::poll(&mut descriptor, 1, millis) };
    result > 0 && descriptor.revents & libc::POLLIN != 0
}

/// Split a buffer into the control sequences it holds.
///
/// A control sequence is `ESC [` followed by parameter bytes and then one
/// final byte. The final byte is what says what the sequence is: `t` for a
/// cell size, `c` for a device identity. Looking for a particular final
/// byte anywhere in the buffer would run one sequence into the next.
fn sequences(text: &str) -> Vec<(&str, char)> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != 0x1b || index + 1 >= bytes.len() || bytes[index + 1] != b'[' {
            index += 1;
            continue;
        }
        let start = index + 2;
        let mut end = start;
        while end < bytes.len() && !(0x40..=0x7e).contains(&bytes[end]) {
            end += 1;
        }
        if end >= bytes.len() {
            break;
        }
        found.push((&text[start..end], bytes[end] as char));
        index = end + 1;
    }
    found
}

/// Parse a cell size reply.
///
/// The reply is `CSI 6 ; <height> ; <width> t`. The buffer may hold more
/// than one sequence, so every candidate is tried and the last one that
/// parses wins.
fn parse_cell_metrics(response: &[u8]) -> Option<CellMetrics> {
    let text = String::from_utf8_lossy(response);
    let mut found = None;
    for (parameters, final_byte) in sequences(&text) {
        if final_byte != 't' {
            continue;
        }
        let mut parts = parameters.split(';');
        if parts.next() != Some("6") {
            continue;
        }
        let Some(height) = parts.next().and_then(|value| value.parse::<u16>().ok()) else {
            continue;
        };
        let Some(width) = parts.next().and_then(|value| value.parse::<u16>().ok()) else {
            continue;
        };
        if width == 0 || height == 0 {
            continue;
        }
        found = Some(CellMetrics { width, height });
    }
    found
}

/// True when a device attributes reply lists Sixel support.
///
/// Sixel is capability number 4. The number has to be compared as a whole
/// parameter: a reply of `?1;24c` does not include Sixel, even though it
/// contains the digit 4.
fn reports_sixel(response: &[u8]) -> bool {
    let text = String::from_utf8_lossy(response);
    sequences(&text)
        .into_iter()
        .any(|(parameters, final_byte)| {
            final_byte == 'c'
                && parameters
                    .strip_prefix('?')
                    .unwrap_or(parameters)
                    .split(';')
                    .any(|parameter| parameter.trim() == "4")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_size_reply_is_parsed() {
        let reply = b"\x1b[6;16;8t";
        assert_eq!(
            parse_cell_metrics(reply),
            Some(CellMetrics {
                width: 8,
                height: 16
            })
        );
    }

    #[test]
    fn a_wide_cell_reply_is_parsed() {
        let reply = b"\x1b[6;36;12t";
        assert_eq!(
            parse_cell_metrics(reply),
            Some(CellMetrics {
                width: 12,
                height: 36
            })
        );
    }

    #[test]
    fn a_reply_of_the_wrong_shape_is_rejected() {
        assert_eq!(parse_cell_metrics(b"\x1b[2;1t"), None);
        assert_eq!(parse_cell_metrics(b"garbage"), None);
        assert_eq!(parse_cell_metrics(b"\x1b[6;0;8t"), None);
        assert_eq!(parse_cell_metrics(b"\x1b[6;16;0t"), None);
    }

    #[test]
    fn a_late_reply_is_still_found_among_the_noise() {
        // A terminal that answers a previous query late leaves its reply in
        // the middle of the buffer. The cell size is still found.
        let reply = b"\x1b[?1;2c\x1b[6;16;8t";
        assert_eq!(
            parse_cell_metrics(reply),
            Some(CellMetrics {
                width: 8,
                height: 16
            })
        );
    }

    #[test]
    fn the_last_cell_size_reply_wins() {
        let reply = b"\x1b[6;16;8t\x1b[6;20;10t";
        assert_eq!(
            parse_cell_metrics(reply),
            Some(CellMetrics {
                width: 10,
                height: 20
            })
        );
    }

    #[test]
    fn a_sixel_reply_is_recognized() {
        assert!(reports_sixel(b"\x1b[?62;4;22c"));
        assert!(reports_sixel(b"\x1b[?1;2;4c"));
    }

    #[test]
    fn a_reply_without_sixel_is_rejected() {
        assert!(!reports_sixel(b"\x1b[?1;2c"));
        assert!(!reports_sixel(b"\x1b[?62;22c"));
    }

    #[test]
    fn a_number_that_merely_contains_four_is_not_sixel() {
        assert!(!reports_sixel(b"\x1b[?1;24c"));
        assert!(!reports_sixel(b"\x1b[?40c"));
        assert!(!reports_sixel(b"\x1b[?4x"));
    }

    #[test]
    fn a_garbage_reply_is_not_sixel() {
        assert!(!reports_sixel(b"hello"));
        assert!(!reports_sixel(b""));
    }

    #[test]
    fn a_sixel_reply_after_other_noise_is_found() {
        assert!(reports_sixel(b"\x1b[6;16;8t\x1b[?62;4;22c"));
    }

    #[test]
    fn the_assumed_cell_size_is_used_when_the_terminal_is_silent() {
        assert_eq!(
            CellMetrics::or_assumed(None),
            CellMetrics {
                width: 8,
                height: 16
            }
        );
    }

    #[test]
    fn a_measured_cell_size_wins_over_the_assumed_one() {
        let measured = CellMetrics {
            width: 10,
            height: 20,
        };
        assert_eq!(CellMetrics::or_assumed(Some(measured)), measured);
    }
}
