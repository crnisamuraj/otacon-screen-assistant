# Architecture

Otacon runs as a single desktop process. Qt Quick owns the window on the main thread. Rust uses Tokio for process I/O and D-Bus. CXX-Qt delivers events to the Qt thread through the QObject queue.

| Module | Responsibility |
|---|---|
| qml/Main.qml | Selects the destination, hides the window before capture, displays the preview and streamed response, and saves preferences and chat references in Qt Settings. |
| src/bridge.rs | Handles user actions and manages a single active request, ownership of the captured image, and cancellation. |
| src/capture.rs | Starts a separate Spectacle instance to capture the selected region. Returns an image or a cancellation result and manages the private temporary directory. |
| src/shortcuts.rs | Registers the application, binds the shortcut, and listens for activation and binding changes in its portal session. |
| src/codex.rs | Exchanges JSON over stdio, checks identity and effective permissions, starts or resumes the thread, matches streamed responses to the thread and turn, and cancels the active request. |
| src/desktop.rs, src/native.h | Validates the local chat link, copies the PNG to the clipboard with Qt, and launches the desktop entry. The user confirms the destination in ChatGPT. |

For Codex, Otacon connects and verifies the profile, then starts or resumes a thread, sends a multimodal turn, and streams the response to completion. Each turn gets its own App Server process, which is cleaned up even if the request fails. For ChatGPT Desktop, Otacon previews the image, copies it to the clipboard, and requests that the desktop app open. Each adapter follows the semantics of its protocol. Qt Settings stores one route per destination. Per-application routing and migration are planned for a later phase.

Protocol references include [Codex App Server](https://developers.openai.com/codex/app-server/), [ChatGPT Desktop deep links](https://learn.chatgpt.com/docs/app/commands), [XDG GlobalShortcuts](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html), and [CXX-Qt](https://kdab.github.io/cxx-qt/book/).
