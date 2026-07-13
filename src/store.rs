use crate::model::PerceptionEvent;
use crate::paths::AppPaths;
use anyhow::{Context, Result};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};

pub fn append(paths: &AppPaths, event: &PerceptionEvent) -> Result<()> {
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&paths.events)
        .with_context(|| format!("could not open {}", paths.events.display()))?;
    serde_json::to_writer(&mut file, event).context("could not serialize perception event")?;
    file.write_all(b"\n")
        .context("could not terminate event record")?;
    file.sync_data().context("could not sync event record")
}

pub fn load(paths: &AppPaths, limit: Option<usize>) -> Result<Vec<PerceptionEvent>> {
    if !paths.events.exists() {
        return Ok(Vec::new());
    }
    let file = fs::File::open(&paths.events)
        .with_context(|| format!("could not open {}", paths.events.display()))?;
    let mut events = Vec::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line.with_context(|| format!("could not read event record {}", index + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        let event = serde_json::from_str::<PerceptionEvent>(&line)
            .with_context(|| format!("event ledger is corrupt at record {}", index + 1))?;
        events.push(event);
    }
    events.reverse();
    if let Some(limit) = limit {
        events.truncate(limit);
    }
    Ok(events)
}

pub fn count(paths: &AppPaths) -> Result<usize> {
    Ok(load(paths, None)?.len())
}
