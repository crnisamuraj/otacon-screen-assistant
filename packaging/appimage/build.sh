#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
binary=$(realpath -- "${1:?Usage: build.sh BINARY RUNTIME OUTPUT.AppImage}")
runtime=$(realpath -- "${2:?Provide a verified Type 2 AppImage runtime for the target architecture}")
output=$(realpath -m -- "${3:?Provide the output AppImage path}")
: "${LINUXDEPLOY:=linuxdeploy}"
: "${QMAKE:=qmake6}"
: "${APPIMAGETOOL:=appimagetool}"
command -v "$LINUXDEPLOY" "$QMAKE" "$APPIMAGETOOL" >/dev/null
test -x "$binary"
test -r "$runtime"
test ! -e "$output"
mkdir -p -- "$(dirname -- "$output")"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT

qmake=$(command -v "$QMAKE")
plugin_dir=$("$qmake" -query QT_INSTALL_PLUGINS)
export OTACON_QMAKE="$qmake" OTACON_QT_PLUGINS="$stage/plugins"
mkdir -p "$OTACON_QT_PLUGINS/platforms"
for plugin in "$plugin_dir"/platforms/libqwayland*.so "$plugin_dir"/platforms/libqoffscreen.so \
    "$plugin_dir"/platforms/libqxcb.so; do
    test -f "$plugin"
    ln -s -- "$plugin" "$OTACON_QT_PLUGINS/platforms/"
done
for category in wayland-decoration-client wayland-graphics-integration-client \
    wayland-shell-integration xcbglintegrations; do
    if [[ -d "$plugin_dir/$category" ]]; then
        ln -s -- "$plugin_dir/$category" "$OTACON_QT_PLUGINS/$category"
    fi
done
# Limit Qt deployment to platform integration. The app uses Qt's built-in
# PNG support, so host image format, GTK and KDE plugins stay on the host.
cat > "$stage/qmake" <<'SH'
#!/bin/sh
set -eu
"$OTACON_QMAKE" "$@" | awk '
    /^QT_INSTALL_PLUGINS:/ { print "QT_INSTALL_PLUGINS:" ENVIRON["OTACON_QT_PLUGINS"]; next }
    { print }
'
SH
chmod 755 "$stage/qmake"
wayland=$(find "$OTACON_QT_PLUGINS/platforms" -maxdepth 1 -name 'libqwayland*.so' -printf '%f;')
export EXTRA_PLATFORM_PLUGINS="${wayland}libqoffscreen.so"
export QMAKE="$stage/qmake" QML_SOURCES_PATHS="$root/qml"
export APPIMAGE_EXTRACT_AND_RUN=1 NO_STRIP=1
app_id=io.otacon.ScreenAssistant
appdir="$stage/AppDir"
"$LINUXDEPLOY" --appdir "$appdir" --plugin qt --executable "$binary" \
    --custom-apprun "$root/packaging/appimage/AppRun" \
    --desktop-file "$root/packaging/$app_id.desktop" \
    --icon-file "$root/packaging/$app_id.svg"

# Use paths relative to the shipped executable so host Qt tools need only
# have the shared-library environment restored before launch.
cat > "$appdir/usr/bin/qt.conf" <<'CONF'
[Paths]
Prefix=..
Plugins=plugins
QmlImports=qml
CONF
test -f "$appdir/usr/qml/QtQuick/Controls/qmldir"
test -f "$appdir/usr/plugins/platforms/libqoffscreen.so"
install -Dm644 "$root/packaging/$app_id.metainfo.xml" "$appdir/usr/share/metainfo/$app_id.metainfo.xml"

ARCH=$(uname -m) "$APPIMAGETOOL" --no-appstream --runtime-file "$runtime" \
    --mksquashfs-opt -processors --mksquashfs-opt 4 "$appdir" "$stage/otacon.AppImage"
install -m755 "$stage/otacon.AppImage" "$output"
