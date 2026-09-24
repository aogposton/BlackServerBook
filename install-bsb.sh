#!/bin/bash
#
# Builds the bsb CLI (release, --features native) and installs it so
# `bsb` always runs the latest build:
#   - the binary itself goes to ~/Applications/bsb
#   - /usr/local/bin/bsb is kept as a symlink to it, since ~/Applications
#     isn't on PATH and a symlink is what actually makes `bsb` runnable
#     from any Terminal location
#
# Run this after pulling changes / whenever you want your installed bsb
# to catch up to the working tree: ./install-bsb.sh
set -e

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Building bsb (release, --features native)..."
cargo build --release --bin bsb --features native

INSTALL_DIR="$HOME/Applications"
BIN_PATH="$INSTALL_DIR/bsb"
LINK_DIR="/usr/local/bin"
LINK_PATH="$LINK_DIR/bsb"

mkdir -p "$INSTALL_DIR"
cp target/release/bsb "$BIN_PATH"
chmod +x "$BIN_PATH"
echo "Installed $BIN_PATH"

mkdir -p "$LINK_DIR" 2>/dev/null || true
if ln -sf "$BIN_PATH" "$LINK_PATH" 2>/dev/null; then
    echo "Linked $LINK_PATH -> $BIN_PATH"
else
    echo "Couldn't write $LINK_PATH (no permission) — run this once, then re-run this script:"
    echo "  sudo mkdir -p \"$LINK_DIR\" && sudo ln -sf \"$BIN_PATH\" \"$LINK_PATH\""
fi

echo "Done — \`bsb\` now runs the build from $(date '+%Y-%m-%d %H:%M:%S')."
