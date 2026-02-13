#!/bin/bash
# build-release.sh
# Multi-platform build script for AZERTY → QWERTY + Vim Trainer

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Get version from Cargo.toml
VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
APP_NAME="azerty-trainer"

echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${BLUE}  Building ${APP_NAME} v${VERSION}${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo ""

# Clean and create releases directory
echo -e "${YELLOW}Cleaning releases directory...${NC}"
rm -rf releases
mkdir -p releases

# Define targets
# Note: To build for all targets, you need to install the targets first:
# rustup target add x86_64-unknown-linux-gnu
# rustup target add x86_64-apple-darwin
# rustup target add aarch64-apple-darwin
# rustup target add x86_64-pc-windows-gnu

TARGETS=(
    "x86_64-unknown-linux-gnu"
    "x86_64-pc-windows-gnu"
)

# Optional: Add other targets if cross-compilation tools are available
# "x86_64-apple-darwin"
# "aarch64-apple-darwin"
# "x86_64-pc-windows-gnu"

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
        
        # Create target directory
        mkdir -p "releases/$target"
        
        # Copy binary
        if [[ "$target" == *"windows"* ]]; then
            cp "target/$target/release/${APP_NAME}.exe" "releases/$target/"
            BINARY_NAME="${APP_NAME}.exe"
        else
            cp "target/$target/release/${APP_NAME}" "releases/$target/"
            BINARY_NAME="${APP_NAME}"
        fi
        
        # Copy documentation
        cp ../README.md "releases/$target/" 2>/dev/null || true
        cp ../LICENSE "releases/$target/" 2>/dev/null || true
        cp ../docs/USER_GUIDE.md "releases/$target/" 2>/dev/null || true
        cp ../docs/CHANGELOG.md "releases/$target/" 2>/dev/null || true
        
        # Copy lessons data
        cp -r data "releases/$target/"
        echo -e "${GREEN}✓ Copied lessons data${NC}"
        
        # Create archive
        cd releases
        if [[ "$target" == *"windows"* ]]; then
            # Try to use zip for Windows, fallback to tar.gz if not available
            if command -v zip &> /dev/null; then
                ARCHIVE_NAME="${APP_NAME}-${VERSION}-${target}.zip"
                zip -r "$ARCHIVE_NAME" "$target" -x "*.DS_Store"
                echo -e "${GREEN}✓ Created $ARCHIVE_NAME${NC}"
            else
                echo -e "${YELLOW}Warning: 'zip' command not found, using tar.gz for Windows${NC}"
                ARCHIVE_NAME="${APP_NAME}-${VERSION}-${target}.tar.gz"
                tar -czf "$ARCHIVE_NAME" "$target"
                echo -e "${GREEN}✓ Created $ARCHIVE_NAME${NC}"
            fi
        else
            ARCHIVE_NAME="${APP_NAME}-${VERSION}-${target}.tar.gz"
            tar -czf "$ARCHIVE_NAME" "$target"
            echo -e "${GREEN}✓ Created $ARCHIVE_NAME${NC}"
        fi
        cd ..
        
        # Show binary size
        if [[ "$target" == *"windows"* ]]; then
            ls -lh "releases/$target/${BINARY_NAME}" | awk '{print $5, $9}'
        else
            ls -lh "releases/$target/${BINARY_NAME}" | awk '{print $5, $9}'
        fi
    else
        echo -e "${RED}✗ Build failed for $target${NC}"
    fi
    
    echo ""
done

echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${GREEN}Build complete!${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo ""
echo -e "${YELLOW}Release artifacts in releases/:${NC}"
ls -lh releases/*.tar.gz releases/*.zip 2>/dev/null || echo "  No archives created"
echo ""
echo -e "${YELLOW}To install locally:${NC}"
echo "  cargo install --path ."
echo ""
echo -e "${YELLOW}To run:${NC}"
echo "  ./target/release/${APP_NAME}"
echo ""
