#!/bin/bash
# build-all.sh
# Execute Rust, .NET and Go build scripts

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${BLUE}  Building ALL Quibord Versions (Rust, .NET & Go)${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo ""

# Build Rust
./build-rust.sh

echo ""

# Build .NET
./build-dotnet.sh

echo ""

# Build Go
./build-go.sh

echo ""
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
echo -e "${GREEN}All builds complete! Artifacts in releases/${NC}"
echo -e "${BLUE}═══════════════════════════════════════════════════════════${NC}"
ls -R releases/
