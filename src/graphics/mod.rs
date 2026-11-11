//! Terminal graphics support for the capture overlay.
//!
//! eyes1te can show a capture in four ways, and it picks whichever the
//! terminal on the other end actually supports:
//!
//! * The **Kitty** graphics protocol, which places the picture over the cells
//!   beneath it and can resize it without another upload.
//! * **Sixel**, a raster that lands in the cell grid.
//! * The **iTerm2** inline image protocol.
//! * The **half-block raster**, which needs no protocol at all and therefore
//!   works everywhere.
//!
//! The fallback is never a blank panel. A terminal that cannot draw a
//! picture still gets the capture, rendered as terminal-native blocks.
//!
//! The encoders here are hand-rolled. The graphics protocols that exist as
//! crates are built for the "show me this file" case: they own the image
//! identifier, choose their own transport, and give the caller no control
//! over placement, z-order, sub-cell offsets, or the delete verbs. A
//! compositor needs all four of those, and the whole encoder is smaller than
//! the glue needed to work around a crate that hides them.

pub mod base64;
pub mod capabilities;
pub mod cell;
pub mod iterm;
pub mod kitty;
pub mod sixel;
pub mod surface;

pub use capabilities::{Capabilities, GraphicsProtocol, TermEnv};
pub use cell::CellMetrics;
pub use surface::Graphic;

/// Detect what the terminal can do.
///
/// The environment is read first because it is free and it covers the common
/// terminals. When the environment is inconclusive the terminal is asked
/// directly, because a terminal reached through a wrapper reports the
/// wrapper's environment rather than its own.
pub fn detect() -> Capabilities {
    let environment = TermEnv::from_process();
    let detected = capabilities::detect(&environment);
    if detected.protocol != GraphicsProtocol::Raster {
        return detected;
    }
    if environment.ascii_forced() || environment.multiplexed() {
        // The operator asked for the plain path, or a multiplexer is in the
        // way. Asking the terminal would not change the answer.
        return detected;
    }

    if environment.known_unsupported() {
        // The terminal is known to have no image protocol. Asking it would
        // not change the answer.
        return detected;
    }

    // The environment did not name a protocol. Ask the terminal itself.
    let identity = cell::query_identity();
    if identity.sixel {
        return Capabilities {
            protocol: GraphicsProtocol::Sixel,
            kitty: false,
            sixel: true,
            iterm2: false,
        };
    }
    detected
}
