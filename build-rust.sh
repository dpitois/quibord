#!/bin/bash
# build-rust.sh
# Multi-platform build script for Quibord Rust (linux and windows)

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

ROOT_DIR=$(pwd)
PROJECT_DIR="quibord-rs"
APP_NAME="quibord-rs"
RELEASE_BASE="$ROOT_DIR/releases/rust"

# Clean and create releases directory
echo -e "${YELLOW}Cleaning releases directory...${NC}"
rm -rf "$RELEASE_BASE"
mkdir -p "$RELEASE_BASE"

cd "$PROJECT_DIR"

# Get version from Cargo.toml
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)

echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${BLUE}  Building ${APP_NAME} v${VERSION} (Rust)${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo ""

TARGETS=(
    "x86_64-unknown-linux-gnu"
    "x86_64-pc-windows-gnu"
)

echo -e "${YELLOW}Targets to build:${NC}"
for target in "${TARGETS[@]}"; do
    echo "  - $target"
done
echo ""

# Build for each target
for target in "${TARGETS[@]}"; do
    echo -e "${BLUE}───────────────────────────────────────────────────────────${NC}"
    echo -e "${YELLOW}Building for $target...${NC}"
    echo -e "${BLUE}───────────────────────────────────────────────────────────${NC}"
    
    # Check if target is installed
    if ! rustup target list --installed | grep -q "$target"; then
        echo -e "${YELLOW}Target $target not installed. Installing...${NC}"
        rustup target add "$target" || {
            echo -e "${RED}Failed to install target $target. Skipping...${NC}"
            continue
        }
    fi
    
    # Build
    if cargo build --release --target "$target"; then
        echo -e "${GREEN}✓ Build successful for $target${NC}"
        
        # Create target directory in releases
        REL_DIR="$RELEASE_BASE/$target"
        mkdir -p "$REL_DIR"
        
        # Copy binary
        if [[ "$target" == *"windows"* ]]; then
            cp "target/$target/release/${APP_NAME}.exe" "$REL_DIR/"
            BINARY_NAME="${APP_NAME}.exe"
        else
            cp "target/$target/release/${APP_NAME}" "$REL_DIR/"
            BINARY_NAME="${APP_NAME}"
        fi
        
        # Copy documentation
        cp "$ROOT_DIR/README.md" "$REL_DIR/" 2>/dev/null || true
        cp "$ROOT_DIR/LICENSE" "$REL_DIR/" 2>/dev/null || true
        cp "$ROOT_DIR/docs/USER_GUIDE.md" "$REL_DIR/" 2>/dev/null || true
        
        # Copy lessons data
        mkdir -p "$REL_DIR/data"
        cp -r data/* "$REL_DIR/data/"
        cp -r "$ROOT_DIR/lessons" "$REL_DIR/data/"
        echo -e "${GREEN}✓ Copied lessons data${NC}"
        
        # Create archive
        cd "$RELEASE_BASE"
        if [[ "$target" == *"windows"* ]]; then
            if command -v zip &> /dev/null; then
                ARCHIVE_NAME="${APP_NAME}-${VERSION}-${target}.zip"
                zip -r "$ARCHIVE_NAME" "$target" -x "*.DS_Store"
                echo -e "${GREEN}✓ Created $ARCHIVE_NAME${NC}"
            else
                ARCHIVE_NAME="${APP_NAME}-${VERSION}-${target}.tar.gz"
                tar -czf "$ARCHIVE_NAME" "$target"
                echo -e "${GREEN}✓ Created $ARCHIVE_NAME${NC}"
            fi
        else
            ARCHIVE_NAME="${APP_NAME}-${VERSION}-${target}.tar.gz"
            tar -czf "$ARCHIVE_NAME" "$target"
            echo -e "${GREEN}✓ Created $ARCHIVE_NAME${NC}"
        fi
        cd "$ROOT_DIR/$PROJECT_DIR"
    else
        echo -e "${RED}✗ Build failed for $target${NC}"
    fi
done

echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${GREEN}Rust Build complete! Artifacts in releases/rust/${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
