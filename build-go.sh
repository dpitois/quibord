#!/bin/bash

# build-go.sh - Multi-platform build and packaging script for the Go version of Quibord

set -e

# Get the script's directory to handle relative paths correctly
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
ROOT_DIR="$SCRIPT_DIR"
OUTPUT_BASE="$ROOT_DIR/releases/go"
APP_NAME="quibord-go"
VERSION="0.1.0"

# Clean and create output directory
rm -rf "$OUTPUT_BASE"
mkdir -p "$OUTPUT_BASE"

cd "$ROOT_DIR/quibord-go" || exit

# Define targets: GOOS, GOARCH, suffix, archive_type
# Only targeting Linux and Windows to match other ports
TARGETS=(
    "linux,amd64,,tar.gz"
    "windows,amd64,.exe,zip"
)

for target in "${TARGETS[@]}"; do
    IFS=',' read -r OS ARCH SUFFIX ARCHIVE_TYPE <<< "$target"
    
    TARGET_NAME="${OS}-${ARCH}"
    REL_DIR="$OUTPUT_BASE/$TARGET_NAME"
    BINARY_NAME="quibord${SUFFIX}"
    
    echo "───────────────────────────────────────────────────────────"
    echo "Building for $OS ($ARCH)..."
    echo "───────────────────────────────────────────────────────────"
    
    mkdir -p "$REL_DIR"
    
    # Build binary
    GOOS=$OS GOARCH=$ARCH go build -o "$REL_DIR/$BINARY_NAME" "./cmd/quibord/main.go"
    
    # Copy documentation
    cp "$ROOT_DIR/README.md" "$REL_DIR/" 2>/dev/null || true
    cp "$ROOT_DIR/LICENSE" "$REL_DIR/" 2>/dev/null || true
    cp "$ROOT_DIR/docs/USER_GUIDE.md" "$REL_DIR/" 2>/dev/null || true
    
    # Copy lessons data (from root)
    cp -r "$ROOT_DIR/lessons" "$REL_DIR/"
    
    # Copy local data (config/stats)
    mkdir -p "$REL_DIR/data"
    cp -r "$ROOT_DIR/quibord-go/data/"* "$REL_DIR/data/"
    
    echo "✓ Build successful and assets copied"
    
    # Create archive
    cd "$OUTPUT_BASE"
    if [[ "$ARCHIVE_TYPE" == "zip" ]] && command -v zip &> /dev/null; then
        ARCHIVE_NAME="${APP_NAME}-${VERSION}-${TARGET_NAME}.zip"
        zip -r "$ARCHIVE_NAME" "$TARGET_NAME" -x "*.DS_Store"
        echo "✓ Created $ARCHIVE_NAME"
    else
        ARCHIVE_NAME="${APP_NAME}-${VERSION}-${TARGET_NAME}.tar.gz"
        tar -czf "$ARCHIVE_NAME" "$TARGET_NAME"
        echo "✓ Created $ARCHIVE_NAME"
    fi
    cd "$ROOT_DIR/quibord-go"
done

echo ""
echo "═══════════════════════════════════════════════════════════"
echo "Go Build & Packaging complete! Artifacts in releases/go/"
echo "═══════════════════════════════════════════════════════════"
