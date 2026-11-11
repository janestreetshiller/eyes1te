//! The interactive terminal surface.
//!
//! This is the canonical eyes1te interface. It is a Ratatui dashboard that
//! shows the perception ledger, and it opens a modal overlay for a capture.
//!
//! The surface never prints an internal. Every value it shows is built by
//! `crate::surface`, which projects the model into types that cannot carry a
//! filesystem path, a UUID, or a raw error chain.

pub mod app;
pub mod dashboard;
pub mod overlay;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::io::{self, Stdout};
use std::time::Duration;

use crate::capture;
use crate::graphics::capabilities::Capabilities;
use crate::graphics::cell::CellMetrics;
use crate::graphics::{self, Graphic};
use crate::paths::AppPaths;
use crate::store;
use crate::surface;
use crate::tui::app::{App, LEDGER_LIMIT, Overlay};

/// How long to wait for a keystroke before redrawing.
const TICK: Duration = Duration::from_millis(250);

/// Open the dashboard.
pub fn run(paths: &AppPaths) -> Result<()> {
    let (mut terminal, metrics, capabilities) = start_terminal()?;
    let result = run_loop(&mut terminal, paths, metrics, capabilities);
    let cleanup = stop_terminal(&mut terminal);
    result.and(cleanup)
}

/// Take over the terminal and work out what it can do.
///
/// The terminal is asked directly, rather than trusted to describe itself
/// through environment variables: a terminal reached through a wrapper or a
/// remote shell reports the wrapper's environment rather than its own.
fn start_terminal() -> Result<(
    Terminal<CrosstermBackend<Stdout>>,
    CellMetrics,
    Capabilities,
)> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let capabilities = graphics::detect();
    let metrics = graphics::cell::query_cell_metrics().unwrap_or(CellMetrics::ASSUMED);

    let terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    Ok((terminal, metrics, capabilities))
}

/// Give the terminal back.
fn stop_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

/// The event loop.
fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    paths: &AppPaths,
    metrics: CellMetrics,
    capabilities: Capabilities,
) -> Result<()> {
    let events = store::load(paths, Some(LEDGER_LIMIT))?;
    let mut app = App::new(events, capabilities.protocol, metrics);

    loop {
        terminal.draw(|frame| {
            dashboard::draw(frame, &app);
            if let Some(overlay) = app.overlay.as_mut() {
                overlay::draw(frame, overlay);
            }
            if app.help {
                dashboard::draw_help(frame, frame.area());
            }
        })?;

        draw_picture(terminal, &mut app)?;

        if !event::poll(TICK)? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        match key.code {
            // Escape always closes what is open. It never deletes the ledger
            // event and never touches the retained artifact.
            KeyCode::Esc => {
                if app.help {
                    app.help = false;
                } else if let Some(closed) = app.overlay.take() {
                    close_overlay(terminal, closed)?;
                }
            }
            KeyCode::Char('q') => {
                if app.help {
                    app.help = false;
                } else if let Some(closed) = app.overlay.take() {
                    close_overlay(terminal, closed)?;
                } else {
                    break;
                }
            }
            KeyCode::Char('?') => {
                app.help = !app.help;
            }
            // While the key sheet is open nothing else happens. A capture is
            // an explicit action and must never be a side effect of a key
            // pressed to read the keys.
            _ if app.help => {}
            KeyCode::Char('c') => {
                if app.overlay.is_some() {
                    continue;
                }
                capture_display(terminal, paths, &mut app)?;
            }
            KeyCode::Char('r') => {
                let events = store::load(paths, Some(LEDGER_LIMIT))?;
                app.set_events(events);
                app.report("The ledger was refreshed.");
            }
            // The arrows move the selection in the ledger and scroll the
            // recognized text in the overlay.
            KeyCode::Char('j') | KeyCode::Down => match app.overlay.as_mut() {
                Some(overlay) => overlay.scroll_by(1),
                None => app.select_next(),
            },
            KeyCode::Char('k') | KeyCode::Up => match app.overlay.as_mut() {
                Some(overlay) => overlay.scroll_by(-1),
                None => app.select_previous(),
            },
            KeyCode::Enter => {
                if app.overlay.is_some() {
                    continue;
                }
                open_selected(&mut app);
            }
            KeyCode::PageUp => {
                if let Some(overlay) = app.overlay.as_mut() {
                    overlay.scroll_by(-10);
                }
            }
            KeyCode::PageDown => {
                if let Some(overlay) = app.overlay.as_mut() {
                    overlay.scroll_by(10);
                }
            }
            _ => {}
        }
    }

    // Leave nothing behind in the terminal.
    if let Some(closed) = app.overlay.take() {
        close_overlay(terminal, closed)?;
    }
    Ok(())
}

/// Put the picture on the screen when the overlay is open.
///
/// The picture is only redrawn when it moves. For Kitty that is a placement
/// rather than another upload; for Sixel it is the whole raster.
fn draw_picture(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App) -> Result<()> {
    let Some(overlay) = app.overlay.as_mut() else {
        return Ok(());
    };
    let Some(area) = overlay.image_rect else {
        return Ok(());
    };
    if !overlay.needs_draw(area) {
        return Ok(());
    }
    let metrics = app.metrics;
    let mut out = terminal.backend_mut();
    overlay
        .graphic
        .draw(&mut out, &overlay.image, &overlay.png, area, metrics)?;
    overlay.mark_drawn(area);
    Ok(())
}

/// Capture the first display and open the overlay.
fn capture_display(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    paths: &AppPaths,
    app: &mut App,
) -> Result<()> {
    app.report("Capturing the first display…");
    terminal.draw(|frame| dashboard::draw(frame, app))?;

    match capture::capture_display(paths, 0, true, true) {
        Ok(outcome) => {
            let events = store::load(paths, Some(LEDGER_LIMIT))?;
            app.set_events(events);
            match Overlay::from_outcome(&outcome, app.protocol) {
                Some(overlay) => {
                    app.overlay = Some(overlay);
                    app.report("Captured.");
                }
                None => app.report("Captured, but the picture could not be read back."),
            }
        }
        Err(error) => {
            app.report_failure(surface::failure(&format!("{error:#}")));
        }
    }
    Ok(())
}

/// Open the selected observation.
fn open_selected(app: &mut App) {
    let Some(event) = app.selected_event().cloned() else {
        app.report("There is nothing to open.");
        return;
    };
    match Overlay::from_event(&event, app.protocol) {
        Some(overlay) => {
            app.overlay = Some(overlay);
            app.report("Opened.");
        }
        None => app.report("That observation has no retained picture."),
    }
}

/// Take the picture off the screen and let the terminal forget it.
fn close_overlay(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    overlay: Overlay,
) -> Result<()> {
    let mut out = terminal.backend_mut();
    let mut graphic: Graphic = overlay.graphic;
    graphic.clear(&mut out)?;
    graphic.release(&mut out)?;
    Ok(())
}
