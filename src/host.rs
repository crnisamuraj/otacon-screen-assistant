use std::{ffi::OsString, path::Path, process::Stdio};
use tokio::process::Command;

pub const APP_ID: &str = "io.otacon.ScreenAssistant";

pub fn in_flatpak() -> bool {
    Path::new("/.flatpak-info").is_file()
}

pub fn command(program: &str, cwd: Option<&Path>) -> Command {
    if in_flatpak() {
        let mut command = Command::new("/usr/bin/flatpak-spawn");
        let mut directory = OsString::from("--directory=");
        directory.push(cwd.unwrap_or(Path::new("/")));
        command
            .args(["--host", "--watch-bus"])
            .arg(directory)
            .arg("--")
            .arg(program);
        return command;
    }

    let mut command = Command::new(program);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    if std::env::var_os("OTACON_APPIMAGE").is_some() {
        // Host Qt programs must load their own libraries and plugins.
        if let Some(path) = std::env::var_os("OTACON_HOST_LD_LIBRARY_PATH") {
            command.env("LD_LIBRARY_PATH", path);
        } else {
            command.env_remove("LD_LIBRARY_PATH");
        }
        for key in [
            "OTACON_APPIMAGE",
            "OTACON_HOST_LD_LIBRARY_PATH",
            "APPDIR",
            "APPIMAGE",
        ] {
            command.env_remove(key);
        }
    }
    command
}

pub async fn read_codex_config() -> anyhow::Result<String> {
    if in_flatpak() {
        // Use the same host environment as the Codex process, including CODEX_HOME.
        // The script is fixed and receives no caller-supplied shell arguments.
        let output = command("/bin/sh", None)
            .args([
                "-c",
                r#"path=${CODEX_HOME:-"$HOME/.codex"}/config.toml
if [ -e "$path" ] || [ -L "$path" ]; then exec cat -- "$path"; fi"#,
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|_| {
                anyhow::anyhow!("Flatpak ne može da pristupi Codex konfiguraciji na hostu.")
            })?;
        anyhow::ensure!(
            output.status.success(),
            "Flatpak ne može da pristupi Codex konfiguraciji na hostu."
        );
        return String::from_utf8(output.stdout)
            .map_err(|_| anyhow::anyhow!("Codex konfiguracija nije čitljiva."));
    }

    let home = std::env::var_os("CODEX_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".codex")))
        .ok_or_else(|| anyhow::anyhow!("Codex direktorijum nije dostupan"))?;
    match std::fs::read_to_string(home.join("config.toml")) {
        Ok(body) => Ok(body),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(_) => anyhow::bail!("Codex konfiguracija nije dostupna."),
    }
}
