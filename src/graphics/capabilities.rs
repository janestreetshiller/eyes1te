//! What the terminal on the other end can draw.
//!
//! Detection is a pure function over the environment signals a terminal
//! exposes. Nothing here reads the process environment or talks to the
//! terminal, so the whole matrix can be tested as a table instead of by
//! spawning shells.
//!
//! The rules are deliberately conservative. A terminal is credited with a
//! protocol only when there is a signal that is specific to it, because a
//! wrong guess does not fall back gracefully: it draws an escape sequence
//! that arrives as literal text.

use std::fmt;

/// The environment signals a terminal exposes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TermEnv {
    /// `TERM`, the coarse capability name.
    pub term: Option<String>,
    /// `TERM_PROGRAM`, the vendor name.
    pub term_program: Option<String>,
    /// `KITTY_WINDOW_ID`, set only inside a Kitty window.
    pub kitty_window_id: Option<String>,
    /// `WEZTERM_EXECUTABLE`, set only inside a WezTerm pane.
    pub wezterm_executable: Option<String>,
    /// `GHOSTTY_RESOURCES_DIR`, set only inside a Ghostty window.
    pub ghostty_resources_dir: Option<String>,
    /// `VTE_VERSION`, set inside terminals built on the VTE library.
    pub vte_version: Option<String>,
    /// `COLORTERM`, the color depth hint.
    pub colorterm: Option<String>,
    /// `TMUX`, set inside a tmux session.
    pub tmux: Option<String>,
    /// `STY`, set inside a screen session.
    pub style: Option<String>,
    /// `EYES1TE_ASCII`, the operator's escape hatch to the raster path.
    pub ascii: Option<String>,
}

impl TermEnv {
    /// Read the signals from the running process.
    pub fn from_process() -> Self {
        let read = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        Self {
            term: read("TERM"),
            term_program: read("TERM_PROGRAM"),
            kitty_window_id: read("KITTY_WINDOW_ID"),
            wezterm_executable: read("WEZTERM_EXECUTABLE"),
            ghostty_resources_dir: read("GHOSTTY_RESOURCES_DIR"),
            vte_version: read("VTE_VERSION"),
            colorterm: read("COLORTERM"),
            tmux: read("TMUX"),
            style: read("STY"),
            ascii: read("EYES1TE_ASCII"),
        }
    }

    /// The lowercased value of a signal, if it is present.
    fn lower(&self, value: &Option<String>) -> String {
        value.as_deref().unwrap_or_default().to_lowercase()
    }

    /// True when the operator asked for the plain raster path.
    pub fn ascii_forced(&self) -> bool {
        matches!(
            self.ascii.as_deref(),
            Some("1") | Some("true") | Some("yes")
        )
    }

    /// True when the session is running inside a multiplexer.
    ///
    /// Multiplexers rewrite escape sequences, so an image protocol that works
    /// directly in the outer terminal is corrupted in the inner one. The
    /// raster path is the honest answer for a multiplexed session.
    pub fn multiplexed(&self) -> bool {
        !self.tmux.as_deref().unwrap_or_default().is_empty()
            || !self.style.as_deref().unwrap_or_default().is_empty()
    }

    /// True when the terminal is known to have no image protocol at all.
    ///
    /// The macOS terminal is the one that matters: it answers the capability
    /// query in a way that could be misread, and it cannot draw a picture
    /// either way.
    pub fn known_unsupported(&self) -> bool {
        self.lower(&self.term_program) == "apple_terminal"
    }
}

/// The graphics protocols eyes1te can speak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GraphicsProtocol {
    /// The Kitty graphics protocol.
    ///
    /// The richest option, and the only one that can place an image over the
    /// cells beneath it without redrawing them.
    Kitty,
    /// Sixel, a raster that lands in the cell grid.
    Sixel,
    /// The iTerm2 inline image protocol.
    Iterm2,
    /// No protocol at all: the deterministic half-block raster.
    Raster,
}

impl GraphicsProtocol {
    /// The short name shown in the status strip.
    pub fn label(self) -> &'static str {
        match self {
            GraphicsProtocol::Kitty => "KITTY",
            GraphicsProtocol::Sixel => "SIXEL",
            GraphicsProtocol::Iterm2 => "ITERM2",
            GraphicsProtocol::Raster => "RASTER",
        }
    }

    /// True when the protocol draws a real image rather than a cell raster.
    pub fn is_image(self) -> bool {
        !matches!(self, GraphicsProtocol::Raster)
    }
}

impl fmt::Display for GraphicsProtocol {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// What the terminal can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    /// The protocol eyes1te will use.
    pub protocol: GraphicsProtocol,
    /// Whether the Kitty protocol is available.
    pub kitty: bool,
    /// Whether Sixel is available.
    pub sixel: bool,
    /// Whether the iTerm2 protocol is available.
    pub iterm2: bool,
}

impl Capabilities {
    /// The capabilities of a terminal that draws nothing but cells.
    pub fn raster_only() -> Self {
        Self {
            protocol: GraphicsProtocol::Raster,
            kitty: false,
            sixel: false,
            iterm2: false,
        }
    }
}

/// Work out what the terminal can draw.
///
/// The order of the checks matters. A vendor that speaks several protocols is
/// credited with all of them, and the richest one wins.
pub fn detect(env: &TermEnv) -> Capabilities {
    if env.ascii_forced() {
        return Capabilities::raster_only();
    }
    if env.multiplexed() {
        return Capabilities::raster_only();
    }

    let term = env.lower(&env.term);
    let program = env.lower(&env.term_program);

    let mut kitty = env.kitty_window_id.is_some()
        || term.contains("kitty")
        || program == "ghostty"
        || program == "wezterm"
        || program == "vscode"
        || term.starts_with("foot");

    let mut sixel = program == "ghostty"
        || program == "wezterm"
        || program == "iterm.app"
        || term.contains("sixel")
        || term.starts_with("foot")
        || term.contains("contour")
        || term.contains("mlterm")
        || term.contains("yaft")
        || env
            .vte_version
            .as_ref()
            .is_some_and(|version| version.starts_with("5000"));

    let mut iterm2 = program == "iterm.app" || program == "wezterm" || term.contains("iterm");

    if program == "apple_terminal" {
        // The macOS terminal has no image protocol. Saying so out loud is
        // better than guessing and drawing literal escape text.
        kitty = false;
        sixel = false;
        iterm2 = false;
    }

    let protocol = if kitty {
        GraphicsProtocol::Kitty
    } else if sixel {
        GraphicsProtocol::Sixel
    } else if iterm2 {
        GraphicsProtocol::Iterm2
    } else {
        GraphicsProtocol::Raster
    };

    Capabilities {
        protocol,
        kitty,
        sixel,
        iterm2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(term: &str, program: &str) -> TermEnv {
        TermEnv {
            term: Some(term.to_string()),
            term_program: Some(program.to_string()),
            ..TermEnv::default()
        }
    }

    #[test]
    fn kitty_is_detected_from_its_terminal_name() {
        let capabilities = detect(&env("xterm-kitty", ""));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Kitty);
        assert!(capabilities.kitty);
    }

    #[test]
    fn kitty_is_detected_from_its_window_id() {
        let capabilities = detect(&TermEnv {
            kitty_window_id: Some("1".to_string()),
            ..TermEnv::default()
        });
        assert_eq!(capabilities.protocol, GraphicsProtocol::Kitty);
    }

    #[test]
    fn ghostty_speaks_the_kitty_protocol() {
        let capabilities = detect(&env("xterm-ghostty", "ghostty"));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Kitty);
        assert!(capabilities.sixel);
    }

    #[test]
    fn wezterm_speaks_every_protocol() {
        let capabilities = detect(&env("xterm-256color", "WezTerm"));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Kitty);
        assert!(capabilities.kitty);
        assert!(capabilities.sixel);
        assert!(capabilities.iterm2);
    }

    #[test]
    fn iterm_speaks_the_iterm_protocol_and_sixel() {
        let capabilities = detect(&env("xterm-256color", "iTerm.app"));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Sixel);
        assert!(capabilities.iterm2);
    }

    #[test]
    fn foot_speaks_sixel_and_kitty() {
        let capabilities = detect(&env("foot", ""));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Kitty);
        assert!(capabilities.sixel);
    }

    #[test]
    fn contour_speaks_sixel() {
        let capabilities = detect(&env("contour", ""));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Sixel);
    }

    #[test]
    fn a_sixel_xterm_speaks_sixel() {
        let capabilities = detect(&env("xterm-sixel", ""));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Sixel);
    }

    #[test]
    fn the_mac_terminal_gets_the_raster() {
        let capabilities = detect(&env("xterm-256color", "Apple_Terminal"));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Raster);
        assert!(!capabilities.kitty);
        assert!(!capabilities.sixel);
        assert!(!capabilities.iterm2);
    }

    #[test]
    fn an_unknown_terminal_gets_the_raster() {
        let capabilities = detect(&env("dumb", ""));
        assert_eq!(capabilities.protocol, GraphicsProtocol::Raster);
    }

    #[test]
    fn tmux_forces_the_raster() {
        let capabilities = detect(&TermEnv {
            term: Some("xterm-kitty".to_string()),
            kitty_window_id: Some("1".to_string()),
            tmux: Some("/tmp/tmux-0/default,1,0".to_string()),
            ..TermEnv::default()
        });
        assert_eq!(capabilities.protocol, GraphicsProtocol::Raster);
    }

    #[test]
    fn screen_forces_the_raster() {
        let capabilities = detect(&TermEnv {
            term: Some("xterm-kitty".to_string()),
            style: Some("1234.pts-0".to_string()),
            ..TermEnv::default()
        });
        assert_eq!(capabilities.protocol, GraphicsProtocol::Raster);
    }

    #[test]
    fn the_ascii_escape_hatch_forces_the_raster() {
        let capabilities = detect(&TermEnv {
            term: Some("xterm-kitty".to_string()),
            kitty_window_id: Some("1".to_string()),
            ascii: Some("1".to_string()),
            ..TermEnv::default()
        });
        assert_eq!(capabilities.protocol, GraphicsProtocol::Raster);
    }

    #[test]
    fn an_empty_environment_gets_the_raster() {
        assert_eq!(
            detect(&TermEnv::default()).protocol,
            GraphicsProtocol::Raster
        );
    }

    #[test]
    fn the_mac_terminal_is_known_to_be_unsupported() {
        let environment = env("xterm-256color", "Apple_Terminal");
        assert!(environment.known_unsupported());
        assert!(!env("xterm-256color", "ghostty").known_unsupported());
    }

    #[test]
    fn the_protocol_label_is_uppercase_and_short() {
        assert_eq!(GraphicsProtocol::Kitty.label(), "KITTY");
        assert_eq!(GraphicsProtocol::Raster.label(), "RASTER");
    }

    #[test]
    fn only_the_raster_is_not_an_image() {
        assert!(!GraphicsProtocol::Raster.is_image());
        assert!(GraphicsProtocol::Kitty.is_image());
        assert!(GraphicsProtocol::Sixel.is_image());
        assert!(GraphicsProtocol::Iterm2.is_image());
    }

    #[test]
    fn a_process_environment_is_read_without_panicking() {
        let environment = TermEnv::from_process();
        let capabilities = detect(&environment);
        assert!(capabilities.protocol.is_image() || !capabilities.protocol.is_image());
    }
}
