#!/bin/bash

# build-go.sh - Build script for the Go version of Quibord

OUTPUT_DIR="../releases/go"

mkdir -p releases/go

cd quibord-go || exit

echo "Building for Linux (x64)..."
GOOS=linux GOARCH=amd64 go build -o "$OUTPUT_DIR/quibord-linux-x64" "./cmd/quibord/main.go"

echo "Building for Windows (x64)..."
GOOS=windows GOARCH=amd64 go build -o "$OUTPUT_DIR/quibord-windows-x64.exe" "./cmd/quibord/main.go"

echo "Building for macOS (Intel)..."
GOOS=darwin GOARCH=amd64 go build -o "$OUTPUT_DIR/quibord-darwin-x64" "./cmd/quibord/main.go"

echo "Building for macOS (Apple Silicon)..."
GOOS=darwin GOARCH=arm64 go build -o "$OUTPUT_DIR/quibord-darwin-arm64" "./cmd/quibord/main.go"

echo "Build complete. Binaries are in releases/go"
