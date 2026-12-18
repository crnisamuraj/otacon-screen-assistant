#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
output=$(realpath -m -- "${1:?Usage: build.sh OUTPUT.flatpak [RUST_TOOLCHAIN_DIR]}")
branch=6.11
app_id=io.otacon.ScreenAssistant
if [[ -n ${2:-} ]]; then
    toolchain=$(realpath -- "$2")
else
    toolchain="$(flatpak info --show-location org.freedesktop.Sdk.Extension.rust-stable//25.08)/files"
fi
test -x "$toolchain/bin/rustc"
test -x "$toolchain/bin/cargo"
test ! -e "$output"
flatpak info org.kde.Platform//"$branch" >/dev/null
flatpak info org.kde.Sdk//"$branch" >/dev/null
mkdir -p -- "$(dirname -- "$output")"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
mkdir -p "$stage/src" "$stage/work/cargo"
cp -a "$root"/{assets,packaging,qml,src,Cargo.toml,Cargo.lock,Makefile,build.rs} "$stage/src/"

# Fetch the exact Cargo.lock inputs outside the Flatpak build sandbox. The
# actual build uses only these vendored crates and does not have networking.
(
    cd "$stage/src"
    cargo vendor --locked "$stage/work/vendor"
) > "$stage/work/cargo/config.toml"
# cargo vendor wrote the host path into the config. Point it at the same
# directory under its mount point inside the SDK.
sed -i 's|^directory = .*|directory = "/run/otacon-build/vendor"|' "$stage/work/cargo/config.toml"

flatpak build-init "$stage/app" "$app_id" org.kde.Sdk org.kde.Platform "$branch"
# The shell command expands its variables inside the SDK.
# shellcheck disable=SC2016
flatpak build --die-with-parent --unshare=network \
    --bind-mount=/run/otacon-build="$stage/work" \
    --bind-mount=/run/otacon-rust="$toolchain" \
    --bind-mount=/run/otacon-src="$stage/src" \
    --build-dir=/run/otacon-src \
    --env=PATH=/run/otacon-rust/bin:/usr/bin \
    --env=CARGO_HOME=/run/otacon-build/cargo \
    --env=CARGO_TARGET_DIR=/run/otacon-build/target \
    --env=CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" \
    "$stage/app" sh -ec '
        export QMAKE=$(command -v qmake6 || command -v qmake)
        cargo build --release --frozen
        make PREFIX=/app BINARY="$CARGO_TARGET_DIR/release/otacon-screen-assistant" install
    '
flatpak build-finish --command=otacon-screen-assistant --no-inherit-permissions \
    --socket=wayland --device=dri --talk-name=org.freedesktop.Flatpak "$stage/app"
flatpak build-export "$stage/repo" "$stage/app" stable
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$stage/repo" "$stage/otacon.flatpak" "$app_id" stable
install -m644 "$stage/otacon.flatpak" "$output"
