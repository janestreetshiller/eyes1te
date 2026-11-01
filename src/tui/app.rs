//! The state of the interactive surface.

use crate::graphics::Graphic;
use crate::graphics::capabilities::GraphicsProtocol;
use crate::graphics::cell::CellMetrics;
use crate::model::PerceptionEvent;
use crate::surface::{self, EventCard, Failure};
use crate::thumbnail::Thumbnail;
use image::DynamicImage;
use ratatui::layout::Rect;

/// How many observations the ledger holds.
pub const LEDGER_LIMIT: usize = 64;

/// The interactive state of the dashboard.
pub struct App {
    /// The observations in the ledger, most recent first.
    pub cards: Vec<EventCard>,
    /// The raw events, so the detail panel can be built from the model.
    pub events: Vec<PerceptionEvent>,
    /// The selected row.
    pub selected: usize,
    /// The open capture overlay.
    pub overlay: Option<Overlay>,
    /// The line under the header.
    pub message: String,
    /// The failure of the last action, if it failed.
    pub failure: Option<Failure>,
    /// The graphics protocol the terminal speaks.
    pub protocol: GraphicsProtocol,
    /// The pixel size of one terminal cell.
    pub metrics: CellMetrics,
    /// Whether the key sheet is open.
    pub help: bool,
}

impl App {
    /// Build the state from a ledger.
    pub fn new(
        events: Vec<PerceptionEvent>,
        protocol: GraphicsProtocol,
        metrics: CellMetrics,
    ) -> Self {
        let cards = surface::cards(&events);
        Self {
            cards,
            events,
            selected: 0,
            overlay: None,
            message: "Ready — look first, touch second.".to_string(),
            failure: None,
            protocol,
            metrics,
            help: false,
        }
    }

    /// Replace the ledger.
    pub fn set_events(&mut self, events: Vec<PerceptionEvent>) {
        self.events = events;
        self.cards = surface::cards(&self.events);
        if self.selected >= self.cards.len() {
            self.selected = self.cards.len().saturating_sub(1);
        }
    }

    /// The number of observations in the ledger.
    pub fn len(&self) -> usize {
        self.cards.len()
    }

    /// Whether the ledger is empty.
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// The number of observations that were captures.
    pub fn captures(&self) -> usize {
        self.cards
            .iter()
            .filter(|card| card.observation == surface::Observation::Capture)
            .count()
    }

    /// Move the selection down.
    pub fn select_next(&mut self) {
        if self.cards.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.cards.len();
    }

    /// Move the selection up.
    pub fn select_previous(&mut self) {
        if self.cards.is_empty() {
            return;
        }
        self.selected = if self.selected == 0 {
            self.cards.len() - 1
        } else {
            self.selected - 1
        };
    }

    /// The selected event, if there is one.
    pub fn selected_event(&self) -> Option<&PerceptionEvent> {
        self.events.get(self.selected)
    }

    /// Report that an action failed.
    pub fn report_failure(&mut self, failure: Failure) {
        self.failure = Some(failure);
        self.message = failure.headline.to_string();
    }

    /// Report that an action succeeded.
    pub fn report(&mut self, message: impl Into<String>) {
        self.failure = None;
        self.message = message.into();
    }
}

/// The capture overlay.
///
/// The recognized text lives only here. It is never written to the ledger and
/// never leaves the process.
pub struct Overlay {
    /// The observation being shown.
    pub event: PerceptionEvent,
    /// The sanitized picture.
    pub image: DynamicImage,
    /// The sanitized picture as it will be transmitted.
    pub png: Vec<u8>,
    /// The recognized text, in memory only.
    pub text: Vec<String>,
    /// The first visible line of recognized text.
    pub scroll: u16,
    /// The raster cache, keyed by the cell grid it was rendered for.
    cached: Option<(u16, u16, Thumbnail)>,
    /// The cell area the picture occupies.
    pub image_rect: Option<Rect>,
    /// The cell area the picture was last drawn into.
    drawn: Option<Rect>,
    /// The picture in the terminal.
    pub graphic: Graphic,
}

impl Overlay {
    /// Build an overlay from an inspection outcome.
    pub fn from_outcome(
        outcome: &crate::model::InspectionOutcome,
        protocol: GraphicsProtocol,
    ) -> Option<Self> {
        let path = outcome.event.artifact_path.as_ref()?;
        let bytes = std::fs::read(path).ok()?;
        let image = image::load_from_memory(&bytes).ok()?;
        let text = outcome
            .ocr_text
            .as_deref()
            .map(|value| value.lines().map(|line| line.to_string()).collect())
            .unwrap_or_default();
        Some(Self {
            event: outcome.event.clone(),
            image,
            png: bytes,
            text,
            scroll: 0,
            cached: None,
            image_rect: None,
            drawn: None,
            graphic: Graphic::new(protocol),
        })
    }

    /// Build an overlay from an event and its retained picture.
    pub fn from_event(event: &PerceptionEvent, protocol: GraphicsProtocol) -> Option<Self> {
        let path = event.artifact_path.as_ref()?;
        let bytes = std::fs::read(path).ok()?;
        let image = image::load_from_memory(&bytes).ok()?;
        Some(Self {
            event: event.clone(),
            image,
            png: bytes,
            text: Vec::new(),
            scroll: 0,
            cached: None,
            image_rect: None,
            drawn: None,
            graphic: Graphic::new(protocol),
        })
    }

    /// The raster for a given cell grid, recomputed only when the size changes.
    pub fn thumbnail(&mut self, columns: u16, rows: u16) -> Option<&Thumbnail> {
        let stale = match &self.cached {
            Some((cached_columns, cached_rows, _)) => {
                *cached_columns != columns || *cached_rows != rows
            }
            None => true,
        };
        if stale {
            self.cached = Some((
                columns,
                rows,
                Thumbnail::from_image(&self.image, columns, rows),
            ));
        }
        self.cached.as_ref().map(|(_, _, thumbnail)| thumbnail)
    }

    /// Scroll the recognized text. The scroll is bounded by the text itself.
    pub fn scroll_by(&mut self, delta: i32) {
        let last = u16::try_from(self.text.len())
            .unwrap_or(u16::MAX)
            .saturating_sub(1);
        let current = i32::from(self.scroll);
        let next = (current + delta).clamp(0, i32::from(last));
        self.scroll = u16::try_from(next).unwrap_or(0);
    }

    /// Whether the picture needs to be drawn again.
    ///
    /// A picture that has not moved is not redrawn: for Kitty that would be a
    /// placement on every frame, and for Sixel it would be the whole raster
    /// on every frame.
    pub fn needs_draw(&self, area: Rect) -> bool {
        self.image_rect != Some(area) || self.drawn != Some(area)
    }

    /// Record that the picture was drawn into `area`.
    pub fn mark_drawn(&mut self, area: Rect) {
        self.image_rect = Some(area);
        self.drawn = Some(area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EventKind;
    use chrono::{TimeZone, Utc};
    use uuid::Uuid;

    fn event() -> PerceptionEvent {
        PerceptionEvent {
            schema_version: 1,
            id: Uuid::new_v4(),
            observed_at: Utc.with_ymd_and_hms(2026, 10, 20, 20, 29, 47).unwrap(),
            kind: EventKind::Capture,
            accepted: true,
            source: "display:3:2560x1440".to_string(),
            media_type: "image/png".to_string(),
            byte_length: 1024,
            dimensions: Some([2560, 1440]),
            source_sha256: "a".repeat(64),
            sanitized_sha256: "c".repeat(64),
            artifact_path: None,
            ocr: None,
            checks: Vec::new(),
            warnings: Vec::new(),
        }
    }

    fn app() -> App {
        App::new(
            vec![event()],
            GraphicsProtocol::Raster,
            CellMetrics::ASSUMED,
        )
    }

    #[test]
    fn the_selection_wraps_around() {
        let mut state = app();
        state.select_next();
        assert_eq!(state.selected, 0);
        state.select_previous();
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn an_empty_ledger_has_no_selection_to_move() {
        let mut state = App::new(Vec::new(), GraphicsProtocol::Raster, CellMetrics::ASSUMED);
        state.select_next();
        state.select_previous();
        assert_eq!(state.selected, 0);
        assert!(state.is_empty());
    }

    #[test]
    fn replacing_the_ledger_keeps_the_selection_in_range() {
        let mut state = app();
        state.selected = 5;
        state.set_events(Vec::new());
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn the_number_of_captures_is_counted() {
        let mut state = app();
        assert_eq!(state.captures(), 1);
        let mut inspect = event();
        inspect.kind = EventKind::Inspect;
        state.set_events(vec![event(), inspect]);
        assert_eq!(state.captures(), 1);
    }

    #[test]
    fn a_failure_replaces_the_message() {
        let mut state = app();
        state.report_failure(surface::failure("screen-recording-unavailable"));
        assert_eq!(state.message, "Screen recording is not available");
        assert!(state.failure.is_some());
    }

    #[test]
    fn a_success_clears_the_failure() {
        let mut state = app();
        state.report_failure(surface::failure("screen-recording-unavailable"));
        state.report("Captured.");
        assert!(state.failure.is_none());
        assert_eq!(state.message, "Captured.");
    }

    #[test]
    fn an_overlay_scrolls_within_its_text() {
        let mut overlay = Overlay {
            event: event(),
            image: image::DynamicImage::ImageRgb8(image::ImageBuffer::new(2, 2)),
            png: Vec::new(),
            text: vec!["one".to_string(), "two".to_string()],
            scroll: 0,
            cached: None,
            image_rect: None,
            drawn: None,
            graphic: Graphic::new(GraphicsProtocol::Raster),
        };
        overlay.scroll_by(5);
        assert_eq!(overlay.scroll, 1);
        overlay.scroll_by(-5);
        assert_eq!(overlay.scroll, 0);
    }

    #[test]
    fn an_overlay_without_text_cannot_scroll() {
        let mut overlay = Overlay {
            event: event(),
            image: image::DynamicImage::ImageRgb8(image::ImageBuffer::new(2, 2)),
            png: Vec::new(),
            text: Vec::new(),
            scroll: 0,
            cached: None,
            image_rect: None,
            drawn: None,
            graphic: Graphic::new(GraphicsProtocol::Raster),
        };
        overlay.scroll_by(3);
        assert_eq!(overlay.scroll, 0);
    }

    #[test]
    fn a_picture_is_only_drawn_when_it_moves() {
        let mut overlay = Overlay {
            event: event(),
            image: image::DynamicImage::ImageRgb8(image::ImageBuffer::new(2, 2)),
            png: Vec::new(),
            text: Vec::new(),
            scroll: 0,
            cached: None,
            image_rect: None,
            drawn: None,
            graphic: Graphic::new(GraphicsProtocol::Raster),
        };
        let area = Rect::new(0, 0, 10, 5);
        assert!(overlay.needs_draw(area));
        overlay.mark_drawn(area);
        assert!(!overlay.needs_draw(area));
        assert!(overlay.needs_draw(Rect::new(0, 0, 20, 5)));
    }
}
