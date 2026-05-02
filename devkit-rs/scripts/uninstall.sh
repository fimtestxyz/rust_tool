#!/bin/bash

# devkit-rs Uninstall Script

set -e

BINARY_NAME="devkit"
INSTALL_DIR="/usr/local/bin"

echo "🗑  Uninstalling $BINARY_NAME..."

if [ -f "$INSTALL_DIR/$BINARY_NAME" ]; then
    sudo rm "$INSTALL_DIR/$BINARY_NAME"
    echo "✅ Successfully removed $INSTALL_DIR/$BINARY_NAME"
else
    echo "ℹ️  $BINARY_NAME was not found in $INSTALL_DIR."
fi

echo "✨ Uninstallation complete."
