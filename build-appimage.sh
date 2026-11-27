#!/bin/bash
set -e

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$PROJECT_DIR"

echo "==> Building optimized release binary..."
cargo build --release

echo "==> Preparing AppDir..."
APPDIR="$PROJECT_DIR/AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
mkdir -p "$APPDIR/usr/share/applications"
mkdir -p "$APPDIR/usr/share/icons/hicolor/512x512/apps"

cp "$PROJECT_DIR/target/release/cinejoy-desktop" "$APPDIR/usr/bin/cinejoy-desktop"
cp "$PROJECT_DIR/icon.png" "$APPDIR/cinejoy-desktop.png"
cp "$PROJECT_DIR/icon.png" "$APPDIR/usr/share/icons/hicolor/512x512/apps/cinejoy-desktop.png"
ln -sf cinejoy-desktop.png "$APPDIR/.DirIcon"

cat << 'DESKTOP_EOF' > "$APPDIR/cinejoy-desktop.desktop"
[Desktop Entry]
Name=Cinejoy
Comment=Lightweight desktop client for Cinejoy streaming
Exec=cinejoy-desktop %U
Icon=cinejoy-desktop
Terminal=false
Type=Application
Categories=AudioVideo;Video;Player;Network;
StartupWMClass=Cinejoy
DESKTOP_EOF

cp "$APPDIR/cinejoy-desktop.desktop" "$APPDIR/usr/share/applications/cinejoy-desktop.desktop"

cat << 'APPRUN_EOF' > "$APPDIR/AppRun"
#!/bin/sh
HERE="$(dirname "$(readlink -f "${0}")")"
export PATH="${HERE}/usr/bin:${PATH}"
export LD_LIBRARY_PATH="${HERE}/usr/lib:${LD_LIBRARY_PATH}"
exec "${HERE}/usr/bin/cinejoy-desktop" "$@"
APPRUN_EOF
chmod +x "$APPDIR/AppRun"

echo "==> Generating Cinejoy-x86_64.AppImage..."
ARCH=x86_64 appimagetool -n "$APPDIR" "$PROJECT_DIR/Cinejoy-x86_64.AppImage"
echo "==> Done! AppImage created at: $PROJECT_DIR/Cinejoy-x86_64.AppImage"
