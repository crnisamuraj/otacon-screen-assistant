# ADR 1 · Desktop MVP

Use Rust and Qt 6 Quick/QML for the desktop application. CXX-Qt exposes a single controller to the window. Cargo builds the application and locks dependency versions. The initial KDE implementation uses the GlobalShortcuts portal and Spectacle. The development desktop exposes version 2 of the Screenshot portal, and Spectacle provides explicit region selection.

Send images to Codex through the App Server protocol. For ChatGPT Desktop, hand off the image through the clipboard and the desktop entry. A deep link opens a local chat, and the user confirms the attachment in the app. Web integrations are deferred. Capture and AI adapters can change independently of the image preview.
