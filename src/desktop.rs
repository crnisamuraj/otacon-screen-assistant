use crate::host;
use anyhow::{Result, ensure};
use uuid::Uuid;

pub fn target(link: &str) -> Result<Option<String>> {
    let link = link.trim();
    if link.is_empty() {
        return Ok(None);
    }
    let id = link
        .strip_prefix("codex://threads/")
        .and_then(|s| Uuid::parse_str(s).ok());
    ensure!(
        id.is_some(),
        "Paste a chat link in the form codex://threads/<id>, or leave the field blank to choose a chat manually."
    );
    Ok(id.map(|id| format!("codex://threads/{id}")))
}
pub async fn open(link: Option<String>) -> Result<()> {
    // Resolve the user's desktop entry (including local overrides), never a browser URL.
    let mut command = host::command("gtk-launch", None);
    command.arg("chatgpt");
    if let Some(url) = link {
        command.arg(url);
    }
    let status = command.kill_on_drop(true).status().await?;
    ensure!(status.success(), "Could not open ChatGPT Desktop.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selects_only_local_chat_links() {
        let id = Uuid::new_v4();
        let url = format!("codex://threads/{id}");
        assert_eq!(target(&url).unwrap(), Some(url));
        assert!(target("codex://threads/new").is_err());
        assert!(target("https://chatgpt.com").is_err());
        assert_eq!(target("").unwrap(), None);
    }
}
