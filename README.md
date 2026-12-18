# Otacon Screen Assistant

Otacon captures a region you select on a KDE Wayland desktop. You can send the image to Codex and see the response in a Qt Quick window, or copy it for pasting into ChatGPT Desktop.

## Getting started

On a development machine, run `./build/otacon-screen-assistant`. To build from source, run `make`. The build requires Rust and Cargo, a C++ compiler, Qt 6 Base and Declarative with Qt Quick Controls, qmake6, and make. Cargo uses the versions in `Cargo.lock`. If you have multiple Qt installations, set `QMAKE=/usr/bin/qmake6`. The development build was tested on CachyOS with Rust 1.100.0 and Qt 6.12.1.

Screen capture requires Spectacle and a KDE Wayland session. The global shortcut requires a desktop portal with GlobalShortcuts support and a registered Otacon desktop entry. Run `make launcher` to add Otacon to the application menu. If the binary already exists in `build/`, run `python3 packaging/install-launcher.py`. The menu entry points to this checkout. In Otacon, click **Set up shortcut** and confirm the shortcut in the KDE dialog. Otacon suggests **Ctrl+Alt+O** and displays the assigned shortcut. You can change it in KDE's shortcut settings. **Select region** is also available in the app window.

The same Arch recipe works for pacman repositories and the AUR. Build instructions for AppImage, Flatpak, and Arch are in [Linux packaging](packaging/README.md).

## Codex

Sign in to a Codex CLI that supports `app-server`. Otacon was tested with Codex 0.167.1. It verifies permissions and the signed-in account before processing a request. Select **Codex** as the destination, choose **Sample image** or **Select region**, then click **Send to Codex**. You can attach an image with or without a question. Otacon hides its window before region selection starts. Press Esc in the selector to cancel. The automatic send setting applies to manually selected regions when Codex is the destination.

Follow-up images and questions go to the chat shown in the window. Click **New chat** to start a separate conversation with the next request. **Cancel** interrupts the active response. If the connection drops, check the chat before retrying. Otacon remembers the last thread and a fingerprint of the account and workspace. Codex manages the chat history.

## ChatGPT Desktop

This integration requires the `chatgpt.desktop` entry and `gtk-launch`, which Arch Linux provides in the `gtk3` package. Select **ChatGPT Desktop** as the destination. To open a specific local chat, paste the `codex://threads/<uuid>` link from **Copy chat deep link**. Leave the field blank to choose a chat manually.

Select a region or use the sample image, then click **Copy and open ChatGPT**. Otacon copies the image and opens the installed desktop app. Check the chat title, press Ctrl+V to paste the image, and send it from ChatGPT. Otacon shows when the image is ready to paste. Automatic attachment to an existing ChatGPT chat is still under investigation.

## Validation

- `make check` runs the formatter check, Clippy, and local tests. The Qt test uses a real Qt Quick window and an offscreen clipboard with substitutes for Spectacle, App Server, and the desktop launcher. It covers region capture, follow-up requests, duplicate submissions, cancellation, invalid links, and launcher arguments.
- `cargo test --locked live_visual_round_trip -- --ignored` sends two synthetic images to a new test chat using the signed-in Codex account. The second request continues the same thread after the first temporary image and App Server process are gone. The test checks both responses.
- `cargo test --locked live_portal_session -- --ignored` verifies application registration and opens, lists shortcuts in, and closes a session on the active desktop portal. It requires an installed desktop entry.
- For a live desktop check, select content on each monitor, cancel another selection with Esc, and check that focus returns after leaving a fullscreen game. For ChatGPT Desktop, use **Sample image** and a test chat. Verify that ChatGPT Desktop opens and the image appears in the intended chat after pasting.

### Initial validation results

On the development machine, Codex 0.167.1 identified a red circle and then recalled it when shown a blue square in the same thread. The first temporary image and its working directory were removed between requests. The Qt Quick window was displayed and captured with Spectacle on a virtual KWin Wayland desktop. In a separate KDE session, the portal accepted the installed desktop entry and opened and closed a GlobalShortcuts session. Activation from inside a game, physical region selection, and attachment delivery to a specific ChatGPT chat require a live user check.

## Uninstalling

Close Otacon. If you installed the menu entry, remove `io.otacon.ScreenAssistant.desktop` from `$XDG_DATA_HOME/applications`, which defaults to `~/.local/share/applications`. The built executable is in `build/` and Cargo artifacts are in `target/`. Qt Settings stores preferences under the `Otacon` organization and the `otacon-screen-assistant` application. You can manage chat history in Codex after uninstalling Otacon.
