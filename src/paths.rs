use anyhow::{Context, Result, anyhow};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
    pub artifacts: PathBuf,
    pub temporary: PathBuf,
    pub events: PathBuf,
}

impl AppPaths {
    pub fn discover(override_root: Option<&Path>) -> Result<Self> {
        let root = if let Some(path) = override_root {
            path.to_path_buf()
        } else if let Some(path) = std::env::var_os("EYES1TE_HOME") {
            PathBuf::from(path)
        } else {
            dirs::data_local_dir()
                .ok_or_else(|| anyhow!("macOS application-support directory is unavailable"))?
                .join("eyes1te")
        };
        Self::from_root(root)
    }

    pub fn from_root(root: PathBuf) -> Result<Self> {
        let paths = Self {
            artifacts: root.join("artifacts"),
            temporary: root.join("tmp"),
            events: root.join("events.jsonl"),
            root,
        };
        paths.ensure()?;
        Ok(paths)
    }

    pub fn ensure(&self) -> Result<()> {
        for directory in [&self.root, &self.artifacts, &self.temporary] {
            fs::create_dir_all(directory)
                .with_context(|| format!("could not create {}", directory.display()))?;
            secure_directory(directory)?;
        }
        Ok(())
    }

    pub fn artifact_path(&self, id: Uuid) -> PathBuf {
        let day = Utc::now().format("%Y-%m-%d");
        self.artifacts.join(format!("{day}_{id}.png"))
    }

    pub fn temporary_path(&self, label: &str) -> PathBuf {
        self.temporary
            .join(format!("{label}_{}.png", Uuid::new_v4()))
    }
}

#[cfg(unix)]
fn secure_directory(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .with_context(|| format!("could not secure {}", path.display()))
}

#[cfg(not(unix))]
fn secure_directory(_path: &Path) -> Result<()> {
    Ok(())
}

pub fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut options = fs::OpenOptions::new();
    options.create(true).truncate(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .with_context(|| format!("could not write {}", path.display()))?;
    file.write_all(bytes)
        .with_context(|| format!("could not write {}", path.display()))?;
    file.sync_all()
        .with_context(|| format!("could not sync {}", path.display()))
}
