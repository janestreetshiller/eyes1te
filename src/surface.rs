//! The display-facing projection of the model.
//!
//! The terminal answers two questions: what happened, and what does the
//! operator do next. It does not answer where anything is stored, how a
//! digest is built, or what a raw error chain said. Those answers belong to
//! the ledger and to `--json`, which are the automation surfaces.
//!
//! Every value the terminal shows is built here, from the model, into a type
//! that has no field capable of carrying a filesystem path, a UUID, or a raw
//! error. That is what makes the guarantee structural rather than a matter
//! of remembering not to print something.

use crate::model::{EventKind, PerceptionEvent};
use std::path::Path;

/// The number of characters of a digest shown on the surface.
///
/// Enough to recognise a picture from its neighbours. The complete digest
/// stays in the ledger.
const IDENTITY_LENGTH: usize = 10;

/// What kind of observation an event records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observation {
    /// A screen capture.
    Capture,
    /// An image that was brought in from outside.
    Inspect,
}

impl Observation {
    /// The word shown in the ledger.
    pub fn label(self) -> &'static str {
        match self {
            Observation::Capture => "CAPTURE",
            Observation::Inspect => "INSPECT",
        }
    }
}

/// How an observation ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The picture passed every check.
    Accepted,
    /// The picture was refused.
    Rejected,
}

impl Outcome {
    /// The word shown in the ledger.
    pub fn label(self) -> &'static str {
        match self {
            Outcome::Accepted => "ACCEPT",
            Outcome::Rejected => "REJECT",
        }
    }

    /// The mark shown beside the word.
    pub fn glyph(self) -> &'static str {
        match self {
            Outcome::Accepted => "●",
            Outcome::Rejected => "○",
        }
    }

    /// True when the picture passed every check.
    pub fn is_accepted(self) -> bool {
        matches!(self, Outcome::Accepted)
    }
}

/// One observation, ready to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventCard {
    /// The time of day the observation was made, in UTC.
    pub time: String,
    /// What kind of observation it was.
    pub observation: Observation,
    /// The size of the picture, when there was one.
    pub dimensions: String,
    /// A short fingerprint that identifies the picture.
    pub identity: String,
    /// What the picture was: a display, or a file.
    pub subject: String,
    /// How the observation ended.
    pub outcome: Outcome,
    /// Notes that qualify the row.
    pub notes: Vec<String>,
}

/// Project an observation into a row for the ledger.
///
/// The subject of an inspected file is its name and nothing else. A path
/// says where the operator's files live, which is not what a provenance
/// ledger is for.
pub fn card(event: &PerceptionEvent) -> EventCard {
    EventCard {
        time: event.observed_at.format("%H:%M").to_string(),
        observation: match event.kind {
            EventKind::Capture => Observation::Capture,
            EventKind::Inspect => Observation::Inspect,
        },
        dimensions: event
            .dimensions
            .map(|value| format!("{}×{}", value[0], value[1]))
            .unwrap_or_else(|| "—".to_string()),
        identity: fingerprint(&event.sanitized_sha256),
        subject: subject(event),
        outcome: if event.accepted {
            Outcome::Accepted
        } else {
            Outcome::Rejected
        },
        notes: notes(event),
    }
}

/// Project a ledger into rows.
pub fn cards(events: &[PerceptionEvent]) -> Vec<EventCard> {
    events.iter().map(card).collect()
}

/// The detail panel for one observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    /// What the picture was.
    pub subject: String,
    /// When it was observed.
    pub observed: String,
    /// How large it was.
    pub size: String,
    /// The short fingerprint.
    pub identity: String,
    /// Whether the picture was kept.
    pub retention: String,
    /// What was read out of it.
    pub text: String,
}

/// Project an observation into the detail panel.
///
/// The same rule as the ledger applies: a path is an internal, and the panel
/// shows what happened rather than where it happened.
pub fn detail(event: &PerceptionEvent) -> Detail {
    Detail {
        subject: subject(event),
        observed: event
            .observed_at
            .format("%Y-%m-%d %H:%M:%S UTC")
            .to_string(),
        size: event
            .dimensions
            .map(|value| format!("{} × {}", value[0], value[1]))
            .unwrap_or_else(|| "Unknown".to_string()),
        identity: fingerprint(&event.sanitized_sha256),
        retention: if event.artifact_path.is_some() {
            "Kept".to_string()
        } else {
            "Not kept".to_string()
        },
        text: match &event.ocr {
            Some(ocr) => format!("{} lines of text", ocr.line_count),
            None => "Not read".to_string(),
        },
    }
}

/// What the picture was.
fn subject(event: &PerceptionEvent) -> String {
    match event.kind {
        EventKind::Capture => display_subject(&event.source),
        EventKind::Inspect => file_subject(&event.source),
    }
}

/// The display a capture came from.
fn display_subject(source: &str) -> String {
    // The capture path labels a display as `display:<id>:<width>x<height>`.
    let Some(rest) = source.strip_prefix("display:") else {
        return "Display".to_string();
    };
    let id = rest.split(':').next().unwrap_or_default();
    if id.is_empty() {
        "Display".to_string()
    } else {
        format!("Display {id}")
    }
}

/// The file an inspection came from.
fn file_subject(source: &str) -> String {
    let name = Path::new(source)
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty());
    name.unwrap_or_else(|| "Image".to_string())
}

/// The notes that qualify a row.
fn notes(event: &PerceptionEvent) -> Vec<String> {
    let mut notes = Vec::new();
    if let Some(ocr) = &event.ocr {
        notes.push(format!("{} lines of text", ocr.line_count));
    }
    match event.artifact_path.as_deref() {
        Some(_) => notes.push("Kept".to_string()),
        None => notes.push("Not kept".to_string()),
    }
    notes
}

/// A short, recognisable fingerprint of a digest.
fn fingerprint(digest: &str) -> String {
    digest.chars().take(IDENTITY_LENGTH).collect()
}

/// The headline for the vault tile.
///
/// The tile says where the pictures live in terms the operator can act on. It
/// never says the path, because the path is an internal.
pub fn vault_label() -> &'static str {
    "On this Mac"
}

/// The caption for the vault tile.
pub fn vault_caption() -> &'static str {
    "private · sealed"
}

/// The number of observations in each of the last hours.
///
/// The buckets run oldest first, so the meter reads left to right the way
/// time does. An observation older than the window is not counted: the
/// window is a view of recent work, not a total.
pub fn activity(
    events: &[PerceptionEvent],
    hours: usize,
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<u64> {
    let mut buckets = vec![0u64; hours];
    if hours == 0 {
        return buckets;
    }
    for event in events {
        let age = now - event.observed_at;
        let hours_ago = age.num_hours();
        if hours_ago < 0 {
            continue;
        }
        let Some(index) = usize::try_from(hours_ago)
            .ok()
            .and_then(|value| hours.checked_sub(value + 1))
        else {
            continue;
        };
        if let Some(bucket) = buckets.get_mut(index) {
            *bucket += 1;
        }
    }
    buckets
}

/// A failure the operator can act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure {
    /// The short heading.
    pub headline: &'static str,
    /// What to do about it.
    pub remedy: &'static str,
}

/// Turn a failure into something an operator can act on.
///
/// The raw error chain stays out of the terminal. It names frameworks, file
/// paths, and system error codes, none of which the operator can act on. The
/// surface replaces it with a heading and a remedy.
pub fn failure(message: &str) -> Failure {
    let text = message.to_lowercase();
    if text.contains(crate::model::failure::SCREEN_RECORDING) {
        Failure {
            headline: "Screen recording is not available",
            remedy: "Allow Screen Recording for eyes1te in System Settings, then restart it",
        }
    } else if text.contains(crate::model::failure::NO_SUCH_DISPLAY) {
        Failure {
            headline: "That display is not attached",
            remedy: "Run eyes1te doctor to see the displays that are attached",
        }
    } else if text.contains(crate::model::failure::STORE_UNWRITABLE) {
        Failure {
            headline: "The private store is not writable",
            remedy: "Check the ownership and permissions of the data root",
        }
    } else {
        Failure {
            headline: "The capture did not complete",
            remedy: "Run eyes1te doctor for a readiness report",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{OcrSummary, PerceptionEvent};
    use chrono::{TimeZone, Utc};
    use uuid::Uuid;

    fn event(kind: EventKind, source: &str) -> PerceptionEvent {
        PerceptionEvent {
            schema_version: 1,
            id: Uuid::new_v4(),
            observed_at: Utc.with_ymd_and_hms(2026, 10, 20, 20, 29, 47).unwrap(),
            kind,
            accepted: true,
            source: source.to_string(),
            media_type: "image/png".to_string(),
            byte_length: 1024,
            dimensions: Some([2560, 1440]),
            source_sha256: "a".repeat(64),
            sanitized_sha256: "c0214236504e8f".repeat(4),
            artifact_path: Some("/private/var/eyes1te/artifacts/2026-10-20_x.png".to_string()),
            ocr: None,
            checks: Vec::new(),
            warnings: Vec::new(),
        }
    }

    #[test]
    fn a_card_carries_no_filesystem_path() {
        let card = card(&event(EventKind::Capture, "display:3:2560x1440"));
        assert_eq!(card.subject, "Display 3");
        assert!(!card.subject.contains('/'));
    }

    #[test]
    fn an_inspected_file_is_named_but_never_sited() {
        let card = card(&event(
            EventKind::Inspect,
            "/Users/someone/Desktop/private/diagram.webp",
        ));
        assert_eq!(card.subject, "diagram.webp");
        assert!(!card.subject.contains("Desktop"));
        assert!(!card.subject.contains("someone"));
    }

    #[test]
    fn a_card_carries_no_uuid() {
        let source = event(EventKind::Capture, "display:1:100x100");
        let identifier = source.id.to_string();
        let card = card(&source);
        let rendered = format!("{card:?}");
        assert!(!rendered.contains(&identifier));
    }

    #[test]
    fn a_card_carries_only_a_short_fingerprint() {
        let card = card(&event(EventKind::Capture, "display:1:100x100"));
        assert_eq!(card.identity.len(), IDENTITY_LENGTH);
        assert_eq!(card.identity, "c021423650");
    }

    #[test]
    fn a_card_names_the_size_with_a_multiplication_sign() {
        let card = card(&event(EventKind::Capture, "display:3:2560x1440"));
        assert_eq!(card.dimensions, "2560×1440");
    }

    #[test]
    fn a_card_without_dimensions_says_so() {
        let mut source = event(EventKind::Inspect, "a.png");
        source.dimensions = None;
        assert_eq!(card(&source).dimensions, "—");
    }

    #[test]
    fn a_card_reports_the_outcome() {
        let mut source = event(EventKind::Capture, "display:1:100x100");
        assert_eq!(card(&source).outcome, Outcome::Accepted);
        source.accepted = false;
        assert_eq!(card(&source).outcome, Outcome::Rejected);
    }

    #[test]
    fn a_card_notes_that_the_picture_was_kept() {
        let card = card(&event(EventKind::Capture, "display:1:100x100"));
        assert!(card.notes.contains(&"Kept".to_string()));
    }

    #[test]
    fn a_card_notes_when_the_picture_was_not_kept() {
        let mut source = event(EventKind::Capture, "display:1:100x100");
        source.artifact_path = None;
        let card = card(&source);
        assert!(card.notes.contains(&"Not kept".to_string()));
    }

    #[test]
    fn a_card_counts_the_recognized_text() {
        let mut source = event(EventKind::Capture, "display:1:100x100");
        source.ocr = Some(OcrSummary {
            line_count: 47,
            character_count: 900,
            mean_confidence: 0.98,
            text_sha256: "b".repeat(64),
        });
        let card = card(&source);
        assert!(card.notes.contains(&"47 lines of text".to_string()));
    }

    #[test]
    fn a_card_never_carries_the_artifact_path() {
        let source = event(EventKind::Capture, "display:1:100x100");
        let rendered = format!("{:?}", card(&source));
        assert!(!rendered.contains("artifacts"));
        assert!(!rendered.contains(".png"));
    }

    #[test]
    fn a_capture_from_an_unlabelled_source_is_still_named() {
        let card = card(&event(EventKind::Capture, "unknown"));
        assert_eq!(card.subject, "Display");
    }

    #[test]
    fn the_vault_label_never_contains_the_path() {
        let label = vault_label();
        assert!(!label.contains('/'));
        assert!(!label.contains("eyes1te"));
    }

    #[test]
    fn a_screen_recording_failure_becomes_an_action() {
        let failure = failure("capture failed: screen-recording-unavailable");
        assert_eq!(failure.headline, "Screen recording is not available");
        assert!(failure.remedy.contains("Screen Recording"));
    }

    #[test]
    fn a_missing_display_becomes_an_action() {
        let failure = failure("no-such-display");
        assert_eq!(failure.headline, "That display is not attached");
        assert!(failure.remedy.contains("doctor"));
    }

    #[test]
    fn an_unwritable_store_becomes_an_action() {
        let failure = failure("store-unwritable");
        assert_eq!(failure.headline, "The private store is not writable");
    }

    #[test]
    fn an_unknown_failure_stays_actionable() {
        let failure = failure("something else entirely");
        assert_eq!(failure.headline, "The capture did not complete");
        assert!(!failure.remedy.is_empty());
    }

    #[test]
    fn a_failure_never_repeats_the_raw_message() {
        let raw = "/Users/someone/secret/path: permission denied (os error 13)";
        let failure = failure(raw);
        let rendered = format!("{failure:?}");
        assert!(!rendered.contains("secret"));
        assert!(!rendered.contains("os error"));
    }
}
