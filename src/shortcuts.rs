use crate::host;
use anyhow::{Context, Result, anyhow};
use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use futures_util::StreamExt;

async fn portal() -> Result<GlobalShortcuts> {
    let bus = ashpd::zbus::Connection::session().await?;
    if !host::in_flatpak() {
        ashpd::register_host_app_with_connection(bus.clone(), host::APP_ID.parse()?)
            .await
            .context("Could not register Otacon. Check that its desktop launcher is installed.")?;
    }
    Ok(GlobalShortcuts::with_connection(bus).await?)
}

pub async fn listen(status: impl Fn(String), activate: impl Fn()) -> Result<()> {
    let portal = portal().await?;
    let session = portal.create_session(Default::default()).await?;
    let session_path = serde_json::to_value(&session)?;
    let mut activated = portal.receive_activated().await?;
    let mut changed = portal.receive_shortcuts_changed().await?;
    let id = "capture-region";
    let shortcut = NewShortcut::new(id, "Otacon: Select region").preferred_trigger("CTRL+ALT+O");
    let result = portal
        .bind_shortcuts(&session, &[shortcut], None, Default::default())
        .await?
        .response()?;
    let binding = result
        .shortcuts()
        .iter()
        .find(|s| s.id() == id)
        .context("Could not bind the shortcut.")?;
    let description = |s: &str| {
        if s.is_empty() {
            "No shortcut assigned.".into()
        } else {
            format!("Shortcut · {s}")
        }
    };
    status(description(binding.trigger_description()));
    loop {
        tokio::select! {
            event=activated.next()=>{
                let event=event.ok_or_else(||anyhow!("The desktop portal connection closed."))?;
                if session_path==event.session_handle().as_str() && event.shortcut_id()==id {activate();}
            }
            event=changed.next()=>{
                let event=event.ok_or_else(||anyhow!("The desktop portal connection closed."))?;
                if session_path==event.session_handle().as_str(){
                    status(description(event.shortcuts().iter().find(|s|s.id()==id).map(|s|s.trigger_description()).unwrap_or_default()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    #[ignore = "Requires a running desktop portal; creates a session without binding keys"]
    async fn live_portal_session() {
        let proxy = super::portal().await.unwrap();
        let session = proxy.create_session(Default::default()).await.unwrap();
        proxy
            .list_shortcuts(&session, Default::default())
            .await
            .unwrap()
            .response()
            .unwrap();
        session.close().await.unwrap();
    }
}
