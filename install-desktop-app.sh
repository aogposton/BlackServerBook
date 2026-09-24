#!/bin/bash
#
# Builds the desktop GUI (release, macOS .app bundle via `dx bundle
# --macos`) and installs it into ~/Applications, overwriting any previous
# copy — so the app there is always whatever's currently in the working
# tree.
#
# Run this after pulling changes / whenever you want the installed app to
# catch up: ./install-desktop-app.sh
set -e

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Building desktop app (release, macOS bundle)..."
dx bundle --macos --package-types macos --release

APP_SRC=$(find target/dx -type d -name "*.app" -path "*/bundle/macos/*" | head -1)
if [ -z "$APP_SRC" ]; then
    echo "error: no .app bundle found under target/dx after bundling" >&2
    exit 1
fi

INSTALL_DIR="$HOME/Applications"
APP_NAME=$(basename "$APP_SRC")
mkdir -p "$INSTALL_DIR"
rm -rf "$INSTALL_DIR/$APP_NAME"
cp -R "$APP_SRC" "$INSTALL_DIR/$APP_NAME"

echo "Installed $INSTALL_DIR/$APP_NAME"
