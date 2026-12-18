use crate::host;
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
};
use tempfile::TempDir;

pub struct Workspace {
    dir: TempDir,
    _lock: File,
}
impl Workspace {
    pub fn new() -> Result<Arc<Self>> {
        let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") else {
            ensure!(
                !host::in_flatpak(),
                "The Flatpak runtime directory is unavailable."
            );
            // Outside a desktop session rely on TempDir's normal cleanup.
            let dir = tempfile::tempdir()?;
            let lock = File::create_new(dir.path().join("owner.lock"))?;
            lock.lock()?;
            return Ok(Arc::new(Self { dir, _lock: lock }));
        };
        let runtime = PathBuf::from(runtime);
        let runtime = if host::in_flatpak() {
            // Flatpak shares this per-app runtime directory with the host.
            runtime.join("app").join(host::APP_ID)
        } else {
            runtime
        };
        let base = runtime.join("otacon-screen-assistant");
        match DirBuilder::new().mode(0o700).create(&base) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
        let meta = fs::symlink_metadata(&base)?;
        ensure!(
            meta.is_dir() && meta.mode() & 0o077 == 0 && meta.uid() == runtime.metadata()?.uid(),
            "The temporary directory is not private."
        );
        // Serialize recovery with creation so a concurrent instance never sees
        // a new session between the creation of its marker and acquiring its lock.
        let registry = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(base.join(".registry"))?;
        registry.lock()?;
        for entry in fs::read_dir(&base)? {
            let entry = entry?;
            if entry
                .file_name()
                .as_encoded_bytes()
                .starts_with(b"session-")
                && entry.file_type()?.is_dir()
                && let Ok(owner) = File::open(entry.path().join("owner.lock"))
                && owner.try_lock().is_ok()
            {
                fs::remove_dir_all(entry.path())?;
            }
        }
        let dir = tempfile::Builder::new()
            .prefix("session-")
            .tempdir_in(&base)?;
        let lock = File::create_new(dir.path().join("owner.lock"))?;
        lock.lock()?;
        Ok(Arc::new(Self { dir, _lock: lock }))
    }
    pub fn path(&self) -> &Path {
        self.dir.path()
    }
}

pub struct Capture {
    dir: TempDir,
}
impl Capture {
    pub fn path(&self) -> PathBuf {
        self.dir.path().join("capture.png")
    }
    fn new(work: &Workspace) -> Result<Self> {
        Ok(Self {
            dir: tempfile::tempdir_in(work.path())?,
        })
    }
    pub fn sample(work: &Workspace) -> Result<Self> {
        let shot = Self::new(work)?;
        fs::write(shot.path(), include_bytes!("../assets/test-card.png"))?;
        Ok(shot)
    }
    pub async fn region(work: &Workspace) -> Result<Option<Self>> {
        let shot = Self::new(work)?;
        let status = host::command("spectacle", None)
            .args([
                "--new-instance",
                "--background",
                "--nonotify",
                "--region",
                "--output",
            ])
            .arg(shot.path())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .status()
            .await
            .context("Could not start Spectacle")?;
        if !shot.path().exists() && status.success() {
            return Ok(None);
        }
        ensure!(
            status.success(),
            "Spectacle could not complete the capture."
        );
        let metadata = fs::metadata(shot.path())?;
        ensure!(
            metadata.is_file() && metadata.len() > 0 && metadata.len() <= 64 * 1024 * 1024,
            "The capture is empty or larger than 64 MiB."
        );
        Ok(Some(shot))
    }
}
