# Privacy and permissions

Capture starts with an explicit user action. Qt displays the image locally. Sending an image to Codex requires an explicit send or the automatic send setting. Otacon opens no listening network ports.

Otacon launches the local Codex CLI with access to its existing sign-in. It reads configured MCP server names so it can disable those servers in its own process. Before sending a request, it verifies the configuration, visible MCP tools, thread permissions, approval policy, and selected provider. It disables command execution, plugins, hooks, subagents, browser tools, and computer use. Each turn requests an empty set of execution environments. Otacon rejects unknown server requests with an RPC error. When resuming a chat, it verifies a local fingerprint of the account and workspace. The trust boundary includes the installed Codex executable and its local administrator configuration.

Otacon stores temporary captures in a private directory and removes them after processing, discarding the image, or a normal exit. The next capture cleans up abandoned sessions once their locks are released. After a send, the provider can retain the message and image in its own history. Otacon keeps images and responses out of its logs.

Handoff to ChatGPT Desktop changes the system clipboard. A clipboard manager such as Klipper can retain the image according to the user's settings. Otacon passes a validated local chat link or the application name to `gtk-launch`. It renders model responses as plain text. Check the ChatGPT account and chat before pasting.

The Flatpak build for direct distribution can access `org.freedesktop.Flatpak`, which can start host processes with the current user's permissions. Otacon uses fixed commands and arguments for Spectacle, Codex, and ChatGPT Desktop. Otacon and its host processes share the capture through the private runtime directory assigned to the Flatpak app. Trusting this package includes trusting it with host execution.
