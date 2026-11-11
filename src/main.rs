use anyhow::{Result, anyhow};
use clap::{Parser, Subcommand};
use eyes1te::capture;
use eyes1te::model::{DoctorCheck, DoctorReport, InspectionOutcome};
use eyes1te::paths::AppPaths;
use eyes1te::perception::{InspectOptions, inspect_path};
use eyes1te::{ocr, store, tui, verify};
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Parser)]
#[command(
    name = "eyes1te",
    version,
    about = "Private visual inspection with verifiable provenance"
)]
struct Cli {
    /// Emit stable machine-readable JSON.
    #[arg(long, global = true)]
    json: bool,

    /// Override the private data root (or set EYES1TE_HOME).
    #[arg(long, global = true, value_name = "DIRECTORY")]
    home: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Validate, sanitize, hash, and optionally OCR a local image.
    Inspect {
        path: PathBuf,
        /// Run Apple Vision OCR on the sanitized pixels.
        #[arg(long)]
        ocr: bool,
        /// Use the fast recognition pass instead of the accurate one.
        #[arg(long)]
        fast: bool,
        /// Retain the sanitized, metadata-free PNG in the private vault.
        #[arg(long)]
        retain: bool,
    },
    /// Capture one display, sanitize it, and retain the result privately.
    Capture {
        /// Zero-based display index from `eyes1te doctor`.
        #[arg(long)]
        display: Option<usize>,
        /// ScreenCaptureKit window id from `eyes1te windows`.
        #[arg(long)]
        window: Option<u32>,
        /// Run Apple Vision OCR; text is returned but never persisted.
        #[arg(long)]
        ocr: bool,
        /// Use the fast recognition pass instead of the accurate one.
        #[arg(long)]
        fast: bool,
    },
    /// List shareable on-layer windows.
    Windows {
        /// Filter by application name, bundle identifier, or title.
        #[arg(long)]
        app: Option<String>,
    },
    /// Verify retained artifacts against the provenance ledger.
    Verify,
    /// Read recent provenance events.
    History {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Verify storage, Apple Vision, and ScreenCaptureKit readiness.
    Doctor,
    /// Open the canonical terminal dashboard.
    Tui,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("eyes1te: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let paths = AppPaths::discover(cli.home.as_deref())?;
    match cli.command {
        Some(Commands::Inspect {
            path,
            ocr,
            fast,
            retain,
        }) => {
            let outcome = inspect_path(
                &paths,
                &path,
                InspectOptions {
                    run_ocr: ocr,
                    ocr_fast: fast,
                    retain_artifact: retain,
                    ..InspectOptions::default()
                },
            )?;
            print_outcome(&outcome, cli.json)
        }
        Some(Commands::Capture {
            display,
            window,
            ocr,
            fast,
        }) => {
            if display.is_some() && window.is_some() {
                return Err(anyhow!("capture accepts --display or --window, not both"));
            }
            let outcome = if let Some(window_id) = window {
                capture::capture_window(&paths, window_id, ocr, fast)?
            } else {
                capture::capture_display(&paths, display.unwrap_or(0), ocr, fast)?
            };
            print_outcome(&outcome, cli.json)
        }
        Some(Commands::Windows { app }) => {
            let report = capture::list_windows(app.as_deref())?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else if report.windows.is_empty() {
                println!("No shareable windows.");
            } else {
                for window in report.windows {
                    println!(
                        "{}  {}  {}  {}x{}  {}",
                        window.window_id,
                        window.pid,
                        window.application_name,
                        window.width.round() as u32,
                        window.height.round() as u32,
                        if window.title.is_empty() {
                            "(untitled)"
                        } else {
                            window.title.as_str()
                        }
                    );
                }
            }
            Ok(())
        }
        Some(Commands::Verify) => {
            let report = verify::verify(&paths)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("events: {}", report.events);
                println!("retained: {}", report.retained);
                println!("intact: {}", report.intact);
                println!("tampered: {}", report.tampered);
                println!("missing: {}", report.missing);
                println!("not retained: {}", report.not_retained);
                for finding in report.failures() {
                    println!(
                        "{} {} {}",
                        finding.state, finding.observed_at, finding.artifact_path
                    );
                }
            }
            if report.healthy() {
                Ok(())
            } else {
                Err(anyhow!("artifact verification failed"))
            }
        }
        Some(Commands::History { limit }) => {
            let events = store::load(&paths, Some(limit))?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&events)?);
            } else if events.is_empty() {
                println!("No perception events recorded.");
            } else {
                for event in events {
                    println!(
                        "{}  {:?}  {}  {}  {}",
                        event.observed_at.to_rfc3339(),
                        event.kind,
                        event
                            .dimensions
                            .map(|value| format!("{}x{}", value[0], value[1]))
                            .unwrap_or_else(|| "unknown".into()),
                        event.media_type,
                        event.sanitized_sha256
                    );
                }
            }
            Ok(())
        }
        Some(Commands::Doctor) => {
            let report = doctor(&paths);
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("eyes1te {}", report.version);
                println!("data: {}", report.data_root);
                for check in &report.checks {
                    println!(
                        "{} {:<18} {}",
                        if check.ok { "PASS" } else { "FAIL" },
                        check.name,
                        check.detail
                    );
                }
            }
            if report.healthy() {
                Ok(())
            } else {
                Err(anyhow!("one or more readiness checks failed"))
            }
        }
        Some(Commands::Tui) => tui::run(&paths),
        None if io::stdout().is_terminal() => tui::run(&paths),
        None => Err(anyhow!("no command provided; run `eyes1te --help`")),
    }
}

fn print_outcome(outcome: &InspectionOutcome, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(outcome)?);
        return Ok(());
    }
    println!("accepted: {}", outcome.event.accepted);
    println!("event: {}", outcome.event.id);
    println!("type: {}", outcome.event.media_type);
    if let Some([width, height]) = outcome.event.dimensions {
        println!("dimensions: {width}x{height}");
    }
    println!("source sha256: {}", outcome.event.source_sha256);
    println!("sanitized sha256: {}", outcome.event.sanitized_sha256);
    if let Some(path) = &outcome.event.artifact_path {
        println!("artifact: {path}");
    }
    if let Some(text) = &outcome.ocr_text {
        println!("\n--- OCR (not persisted) ---\n{text}");
    }
    Ok(())
}

fn doctor(paths: &AppPaths) -> DoctorReport {
    let mut checks = Vec::new();
    let os = Command::new("sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string());
    checks.push(DoctorCheck {
        name: "macOS".into(),
        ok: os.is_some(),
        detail: os.unwrap_or_else(|| "could not determine macOS version".into()),
    });

    let probe = paths.temporary.join(".write-probe");
    let storage_result =
        std::fs::write(&probe, b"eyes1te").and_then(|_| std::fs::remove_file(&probe));
    checks.push(DoctorCheck {
        name: "private storage".into(),
        ok: storage_result.is_ok(),
        detail: if storage_result.is_ok() {
            paths.root.display().to_string()
        } else {
            format!("not writable: {}", paths.root.display())
        },
    });

    match ocr::ensure_available() {
        Ok(()) => checks.push(DoctorCheck {
            name: "Apple Vision OCR".into(),
            ok: true,
            detail: "on-device recognizer available".into(),
        }),
        Err(error) => checks.push(DoctorCheck {
            name: "Apple Vision OCR".into(),
            ok: false,
            detail: format!("{error:#}"),
        }),
    }

    match capture::display_summary() {
        Ok(displays) => checks.push(DoctorCheck {
            name: "ScreenCaptureKit".into(),
            ok: !displays.is_empty(),
            detail: if displays.is_empty() {
                "no displays detected".into()
            } else {
                displays.join("; ")
            },
        }),
        Err(error) => checks.push(DoctorCheck {
            name: "ScreenCaptureKit".into(),
            ok: false,
            detail: format!(
                "{error:#}. Grant Screen Recording permission and restart eyes1te/Terminal"
            ),
        }),
    }

    DoctorReport {
        version: env!("CARGO_PKG_VERSION").into(),
        data_root: paths.root.display().to_string(),
        event_count: store::count(paths).unwrap_or(0),
        checks,
    }
}
