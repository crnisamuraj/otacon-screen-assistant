# Linux packaging

All three package formats use the Otacon application ID `io.otacon.ScreenAssistant`. Run one copy of Otacon per session when using the global shortcut. Region capture and shortcuts require KDE Wayland, Spectacle, and the KDE portal on the host. The Codex integration requires a signed-in host CLI with `app-server`. The ChatGPT Desktop integration requires the host `chatgpt.desktop` entry and `gtk-launch`. Launching Otacon from the menu uses the desktop session's PATH.

## Arch packages, pacman repositories, and the AUR

```sh
python3 packaging/prepare-release.py
cd dist/arch
makepkg
```

The generator creates a reproducible source archive and writes its SHA-256 into the `PKGBUILD`. It then generates `.SRCINFO` from the recipe. The local recipe reads the archive from the same directory. The build uses the versions in `Cargo.lock` and produces `otacon-screen-assistant-<version>-1-x86_64.pkg.tar.zst` with the default package settings.

- To install locally, pass the package file to `pacman -U`.
- Distribution maintainers can build the same recipe in their own chroot with their versions of Rust, Qt, and Spectacle. On Arch, use `extra-x86_64-build`. If the distribution packages Qt Wayland separately, include that runtime package in the recipe. Binaries built on one distribution can require newer libraries than another provides. Run `repo-add repository.db.tar.zst <package-file>` in the repository directory and follow the repository's signing policy.
- AUR users build the package on their own systems. To prepare an AUR submission, select a license, add `LICENSE`, and host the source archive at a public HTTPS URL. Run the generator with `--project-url`, `--source-url`, and `--license` to produce a recipe that uses the hosted archive and checks its SHA-256. Submit `PKGBUILD` and `.SRCINFO` to the AUR. Before submission, verify the download with `makepkg --verifysource` in a fresh directory.

## AppImage

The build needs a release build of Otacon, `linuxdeploy` with the Qt plugin, `appimagetool`, Qt 6 Quick with the Wayland plugin, and a verified Type 2 runtime for the build architecture. Set `LINUXDEPLOY` to the executable path or put it in PATH. The Qt plugin must be discoverable by linuxdeploy.

```sh
make
packaging/appimage/build.sh build/otacon-screen-assistant /path/to/runtime-x86_64 \
    dist/Otacon-Screen-Assistant-x86_64.AppImage
```

The AppImage bundles Qt libraries, platform plugins, and QML modules. Use `--appimage-extract-and-run` to run it without FUSE. For the global shortcut, use a desktop integration tool or install a desktop entry with the ID `io.otacon.ScreenAssistant` and an `Exec` that points to the AppImage's stable path. A desktop entry installed from a source checkout points to that checkout's executable.

The local AppImage targets its build host. For a public build, choose the oldest supported distribution, build Otacon and its Qt dependencies on that baseline, and test it on the target distributions. Include the licenses and notices for the libraries in the bundle.

## Flatpak

`packaging/flatpak/build.sh` creates a local `.flatpak` bundle with the Flatpak CLI. It uses `org.kde.Platform//6.11`, `org.kde.Sdk//6.11`, Rust, and the locked Cargo dependencies. It takes Rust from `org.freedesktop.Sdk.Extension.rust-stable//25.08` or an explicitly supplied toolchain directory compatible with the SDK. Cargo can download missing crates during preparation. The build inside the SDK runs without network access.

```sh
packaging/flatpak/build.sh dist/Otacon-Screen-Assistant-x86_64.flatpak
flatpak install --user dist/Otacon-Screen-Assistant-x86_64.flatpak
flatpak run io.otacon.ScreenAssistant
```

The Flatpak bundle is intended for direct distribution to users who trust Otacon. It needs Wayland, GPU access, and D-Bus access to `org.freedesktop.Flatpak`. This service can run commands on the host as the current user. Otacon uses it to run Spectacle and Codex, read the Codex configuration, and open ChatGPT Desktop. The capture and Codex working directory live in the private runtime directory that Flatpak shares with the host for this app ID. The host Codex installation manages sign-in and chat history. Flatpak supplies the application identity to the desktop portals.

A Flathub submission would need to address the host dependencies and use of host execution under Flathub's submission requirements.
