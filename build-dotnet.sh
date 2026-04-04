#!/bin/bash
# build-dotnet.sh
# Multi-platform build script for Quibord .NET (linux and windows)

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

ROOT_DIR=$(pwd)
APP_NAME="quibord-net"
PROJECT_PATH="quibord-net/Quibord.Cli/Quibord.Cli.csproj"
RELEASE_BASE="$ROOT_DIR/releases/dotnet"
VERSION="0.1.0" # Could be extracted from csproj if needed

echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${BLUE}  Building ${APP_NAME} v${VERSION} (.NET)${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo ""

# Clean and create releases directory
echo -e "${YELLOW}Cleaning releases directory...${NC}"
rm -rf "$RELEASE_BASE"
mkdir -p "$RELEASE_BASE"

TARGETS=(
    "linux-x64"
    "win-x64"
)

for target in "${TARGETS[@]}"; do
    echo -e "${BLUE}───────────────────────────────────────────────────────────${NC}"
    echo -e "${YELLOW}Publishing for $target...${NC}"
    echo -e "${BLUE}───────────────────────────────────────────────────────────${NC}"
    
    OUT_DIR="$RELEASE_BASE/$target"
    
    # Publish single file self-contained
    dotnet publish "$PROJECT_PATH" \
        -c Release \
        -r "$target" \
        --self-contained true \
        -p:PublishSingleFile=true \
        -p:PublishTrimmed=false \
        -o "$OUT_DIR"
    
    echo -e "${GREEN}✓ Publish successful for $target${NC}"
    
    # Rename binary to just 'quibord' or 'quibord.exe'
    if [[ "$target" == "win-x64" ]]; then
        mv "$OUT_DIR/Quibord.Cli.exe" "$OUT_DIR/quibord.exe"
        BINARY_NAME="quibord.exe"
    else
        mv "$OUT_DIR/Quibord.Cli" "$OUT_DIR/quibord"
        BINARY_NAME="quibord"
    fi
    
    # Copy documentation
    cp "$ROOT_DIR/README.md" "$OUT_DIR/" 2>/dev/null || true
    cp "$ROOT_DIR/LICENSE" "$OUT_DIR/" 2>/dev/null || true
    cp "$ROOT_DIR/docs/USER_GUIDE.md" "$OUT_DIR/" 2>/dev/null || true
    
    # Copy lessons data (from root lessons folder)
    mkdir -p "$OUT_DIR/data"
    cp -r "$ROOT_DIR/lessons" "$OUT_DIR/data/"
    echo -e "${GREEN}✓ Copied lessons data${NC}"
    
    # Create archive
    cd "$RELEASE_BASE"
    if [[ "$target" == "win-x64" ]]; then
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
    cd "$ROOT_DIR"
done

echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${GREEN}.NET Build complete! Artifacts in releases/dotnet/${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
