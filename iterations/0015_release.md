# Itération 0015: Release et Documentation

## 📋 Objectifs

Préparer l'application pour la release :
- Documentation utilisateur complète
- README professionnel
- Builds pour toutes les plateformes
- Packaging et distribution
- Guide de contribution

## 🎯 Livrable

Une application prête pour la distribution :
- README avec instructions d'installation
- Documentation utilisateur
- Binaries pour Linux, macOS, Windows
- Guide de contribution
- Licence et changelog

## ✅ Tâches Techniques

### 1. README.md
```markdown
# AZERTY → QWERTY + Vim Trainer

A terminal-based application to help French developers transition from AZERTY to QWERTY keyboard layout while learning Vim motions.

## Features

- QWERTY typing lessons (10 levels)
- Vim motions training (20 levels)
- Combined QWERTY + Vim challenges
- Real-time statistics and progress tracking
- Sandbox mode for free practice
- Multiple color themes
- Cross-platform (Linux, macOS, Windows)

## Installation

### From source (requires Rust)
```bash
cargo install azerty-trainer
```

### Pre-built binaries
Download from [Releases](https://github.com/yourusername/azerty-trainer/releases)

## Quick Start

```bash
# Run the application
azerty-trainer

# Navigate with arrow keys or hjkl
# Press Enter to select a lesson
# Press 'q' to quit
```

## Usage

### QWERTY Training
Start with Lesson 1 to learn the home row (ASDF JKL;). Progress through 10 levels to master the QWERTY layout.

### Vim Training
Levels 11-30 introduce Vim motions progressively:
- Navigation (hjkl, w, b, e)
- Editing (i, a, d, c, y, p)
- Text objects (iw, i", i{)
- Advanced (/, :, macros)

### Combined Mode
Practice QWERTY typing while using Vim commands to refactor code efficiently.

## Configuration

Edit `~/.config/azerty-trainer/config.toml`:

```toml
[general]
theme = "dracula"
show_keyboard = true

[qwerty]
target_wpm = 60
min_accuracy = 95.0
```

## Keyboard Shortcuts

- `q` - Quit
- `Esc` - Back/Menu
- `Tab` - Toggle keyboard overlay
- `?` - Help

## Building from source

```bash
git clone https://github.com/yourusername/azerty-trainer.git
cd azerty-trainer
cargo build --release
```

## License

MIT License - see LICENSE file
```

### 2. Script de build multi-plateforme
```bash
#!/bin/bash
# build-release.sh

set -e

VERSION=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
TARGETS=(
    "x86_64-unknown-linux-gnu"
    "x86_64-apple-darwin"
    "aarch64-apple-darwin"
    "x86_64-pc-windows-gnu"
)

echo "Building version $VERSION"

for target in "${TARGETS[@]}"; do
    echo "Building for $target..."
    
    cargo build --release --target "$target"
    
    mkdir -p "releases/$target"
    
    if [[ "$target" == *"windows"* ]]; then
        cp "target/$target/release/azerty-trainer.exe" "releases/$target/"
    else
        cp "target/$target/release/azerty-trainer" "releases/$target/"
    fi
    
    # Create archive
    cd releases
    if [[ "$target" == *"windows"* ]]; then
        zip -r "azerty-trainer-$VERSION-$target.zip" "$target"
    else
        tar -czf "azerty-trainer-$VERSION-$target.tar.gz" "$target"
    fi
    cd ..
done

echo "Build complete! Check the releases/ directory."
```

### 3. Documentation utilisateur
```markdown
# User Guide

## Getting Started

### First Launch
When you first launch AZERTY → QWERTY Trainer, you'll see the main dashboard showing your progress and available lessons.

### Starting Your First Lesson
1. Use arrow keys to navigate to "QWERTY Training"
2. Press Enter to see available lessons
3. Select Lesson 1: "Home Row"
4. Follow the on-screen instructions

## Understanding the Interface

### Header
- Shows current lesson title
- Real-time WPM (Words Per Minute)
- Accuracy percentage
- Progress through exercises

### Main Area
- **Target Text**: The text you need to type
- **Your Input**: Shows what you've typed with color coding:
  - Green: Correct
  - Red: Incorrect
  - Yellow: Next character to type

### Keyboard Visualization
- Visual representation of QWERTY layout
- Next key to press highlighted in green
- Error keys shown in red

### Footer
- Available commands
- Contextual help

## Tips for Success

### QWERTY Transition
1. **Week 1-2**: Focus only on QWERTY lessons, don't use Vim yet
2. **Week 3-4**: Start Vim introduction while comfortable with QWERTY
3. **Week 5+**: Use combined mode

### Daily Practice
- Set a daily goal (15 minutes recommended)
- Maintain your streak
- Focus on accuracy before speed
- Review problematic keys in statistics

### Vim Learning Path
1. Master hjkl before anything else
2. Learn insert modes (i, a, o)
3. Practice deletion (x, dd, dw)
4. Master text objects (iw, i", i{)
5. Learn advanced features gradually

## Troubleshooting

### Terminal display issues
If the UI looks broken:
- Ensure your terminal supports Unicode
- Try a different terminal emulator
- Check terminal size (minimum 80x24)

### Keyboard not detected correctly
The application reads raw key input. Some terminal emulators may interfere:
- Disable terminal shortcuts that intercept keys
- Use a terminal with good raw mode support (Alacritty, iTerm2, Windows Terminal)

## Configuration Options

### Themes
Available themes:
- `dracula` (default)
- `gruvbox`
- `nord`
- `solarized-dark`
- `monokai`

### Key Bindings
Customize in config.toml:
```toml
[keybindings]
quit = "q"
help = "?"
menu = "Esc"
```

## FAQ

**Q: Can I use this with AZERTY layout still active?**
A: Yes, but for best results, switch your system to QWERTY before starting.

**Q: How long until I'm proficient?**
A: Most users see significant improvement in 2-4 weeks with daily practice.

**Q: Can I add my own lessons?**
A: Yes! Create TOML files in the lessons directory following the existing format.

**Q: Will this work with my IDE?**
A: The application is standalone, but skills transfer to any editor with Vim mode.
```

### 4. CHANGELOG.md
```markdown
# Changelog

All notable changes to this project will be documented in this file.

## [1.0.0] - 2024-XX-XX

### Added
- Initial release
- 10 QWERTY training levels
- 20 Vim training levels
- Combined QWERTY + Vim mode
- Sandbox mode for free practice
- Statistics tracking and progress persistence
- Multiple color themes (Dracula, Gruvbox, Nord)
- Configuration system
- Cross-platform support (Linux, macOS, Windows)

### Features
- Real-time WPM calculation
- Accuracy tracking
- Error heatmap
- Daily streak tracking
- Vim cheat sheet overlay
- Import custom text files
- Export statistics
```

### 5. CONTRIBUTING.md
```markdown
# Contributing

We welcome contributions! Here's how to get started.

## Development Setup

1. Fork the repository
2. Install Rust (1.70+)
3. Clone your fork
4. Run `cargo build`
5. Run `cargo test`

## Code Style

- Follow Rustfmt conventions (`cargo fmt`)
- Fix Clippy warnings (`cargo clippy`)
- Write tests for new features
- Update documentation

## Pull Request Process

1. Create a feature branch
2. Make your changes
3. Add tests
4. Update CHANGELOG.md
5. Submit PR with clear description

## Reporting Issues

Include:
- OS and terminal emulator
- Rust version (`rustc --version`)
- Steps to reproduce
- Expected vs actual behavior
```

## 🎓 Critères d'Acceptation

- [x] README complet et professionnel
- [x] Documentation utilisateur détaillée
- [x] Builds fonctionnels pour toutes les plateformes
- [x] CHANGELOG maintenu
- [x] LICENCE choisie et incluse
- [x] CONTRIBUTING.md pour les contributeurs
- [x] Tests passent sur toutes les plateformes
- [x] Pas de dépendances système complexes
- [x] Installation simple (binaire ou cargo)

## 📝 Notes

**Temps estimé:** 4-5 heures

**Plateformes cibles:**
- Linux x86_64
- macOS x86_64 et ARM64 (M1/M2)
- Windows x86_64

**Distribution:**
- GitHub Releases (primaire)
- crates.io (optionnel)
- Homebrew (macOS - optionnel)
- AUR (Arch Linux - optionnel)

**Félicitations ! L'application est terminée et prête à être utilisée.** 🎉
