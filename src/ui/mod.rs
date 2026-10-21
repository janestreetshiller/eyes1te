//! The visual language of the eyes1te surface.
//!
//! The palette lives in `theme`, the wordmark in `wordmark`, and the reusable
//! pieces in `widgets`. Screens compose them; they do not define their own
//! colors.

pub mod theme;
pub mod widgets;
pub mod wordmark;
