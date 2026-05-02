#!/bin/bash

# devkit-rs macOS Installation Script
# This script builds the project in release mode and installs the binary to /usr/local/bin.

set -e

# Configuration
BINARY_NAME="devkit"
SOURCE_BINARY="devkit-rs"
INSTALL_DIR="/usr/local/bin"
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "🚀 Starting installation of $BINARY_NAME..."

# 1. Check if running on macOS
if [[ "$OSTYPE" != "darwin"* ]]; then
    echo "⚠️  This script is designed for macOS. You are running on $OSTYPE."
    read -p "Do you want to continue anyway? (y/n) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 1
    fi
fi

# 2. Build in release mode
echo "📦 Building $SOURCE_BINARY in release mode..."
cd "$PROJECT_ROOT/devkit-rs"
cargo build --release

# 3. Check for install directory
if [ ! -d "$INSTALL_DIR" ]; then
    echo "📁 Creating installation directory $INSTALL_DIR..."
    sudo mkdir -p "$INSTALL_DIR"
fi

# 4. Install binary
echo "🚚 Installing binary to $INSTALL_DIR/$BINARY_NAME..."
if [ -w "$INSTALL_DIR" ]; then
    cp "target/release/$SOURCE_BINARY" "$INSTALL_DIR/$BINARY_NAME"
else
    echo "🔑 Administrative privileges required to install to $INSTALL_DIR."
    sudo cp "target/release/$SOURCE_BINARY" "$INSTALL_DIR/$BINARY_NAME"
fi

# 5. Set permissions
echo "🔒 Setting execution permissions..."
sudo chmod +x "$INSTALL_DIR/$BINARY_NAME"

echo "✅ Installation complete!"
echo "✨ You can now use '$BINARY_NAME' from your terminal."

# 6. Verify installation
if command -v $BINARY_NAME >/dev/null 2>&1; then
    echo "🔍 Verification successful: $(which $BINARY_NAME)"
    $BINARY_NAME --help | head -n 1
else
    echo "❌ Verification failed. Please ensure $INSTALL_DIR is in your \$PATH."
fi
