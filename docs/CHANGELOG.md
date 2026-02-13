# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- Project renamed from "AZERTY → QWERTY + Vim Trainer" to **Quibord**.
- Binary renamed to `quibord-rs`.
- Configuration directory moved to `quibord-rs`.

## [0.1.0] - 2024-XX-XX

### Added
- Initial release of Quibord (formerly AZERTY → QWERTY + Vim Trainer)
- **QWERTY Training Module**
  - Progressive typing lessons (10 levels)
  - Home row, top row, bottom row exercises
  - Problematic keys practice (A↔Q, Z↔W, M)
  - Code snippet typing exercises
  - Real-time WPM calculation
  - Accuracy tracking per exercise
  - Visual keyboard overlay with error highlighting
  
- **Vim Training Module**
  - 20 progressive Vim lessons
  - Navigation commands (hjkl, w, b, e, gg, G)
  - Editing commands (i, a, o, x, dd, dw, ciw)
  - Text objects (iw, i", i', i{, i()
  - Visual mode (v, V, Ctrl+v)
  - Search and replace (/pattern, :s)
  - Macros recording and playback
  - Interactive Vim environment with state visualization
  - Vim cheat sheet overlay

- **Sandbox Mode**
  - Free practice with custom text files
  - Built-in code samples in multiple languages
  - Vim command practice on real code
  - Session persistence
  - Statistics tracking in sandbox

- **Statistics System**
  - Persistent storage of all training sessions
  - WPM history tracking
  - Accuracy trends over time
  - Error heatmap visualization
  - Daily streak counter
  - Lesson completion progress
  - Best scores per lesson
  - Session history with detailed stats

- **User Interface**
  - Terminal-based TUI using Ratatui
  - Multiple color themes (Dracula, Gruvbox, Nord, Monokai, Solarized)
  - Animated progress indicators
  - Toast notifications
  - Confirmation dialogs
  - Responsive layout (80x24 minimum)
  - Keyboard visualization widget
  - Real-time typing feedback

- **Configuration System**
  - TOML-based configuration files
  - Theme selection
  - Keyboard overlay customization
  - Target WPM and accuracy settings
  - Customizable keybindings
  - Platform-specific config directories
  - In-app configuration editor

- **Terminal Support**
  - Cross-platform terminal handling (Linux, macOS, Windows)
  - Raw mode input processing
  - Unicode support
  - Alternate screen buffer
  - Mouse support (optional)
  - Terminal resize handling

- **Lessons System**
  - TOML-based lesson definitions
  - Multiple exercise types (typing, vim)
  - Progressive difficulty
  - Target WPM per exercise
  - Success criteria configuration
  - Lesson selection interface
  - Progress tracking per lesson

- **Documentation**
  - Comprehensive README
  - User Guide with detailed instructions
  - Contributing guidelines
  - Architecture specifications
  - Iteration-based development documentation
  - Code documentation and comments

### Technical Details

- **Stack**: Rust 2021 Edition
- **Key Dependencies**:
  - `ratatui` 0.24 - Terminal UI framework
  - `crossterm` 0.27 - Cross-platform terminal manipulation
  - `serde` 1.0 - Serialization
  - `chrono` 0.4 - Date/time handling
  - `anyhow` 1.0 - Error handling
  - `directories` 5.0 - Platform directories
  - `unicode-width` 0.1 - Unicode width calculation
  - `uuid` 1.0 - Unique identifiers

- **Architecture**:
  - Modular design with separate modes
  - Event-driven architecture
  - State management per mode
  - Cached widgets for performance
  - Platform-agnostic path handling

### Known Issues
- None reported for initial release

### Security
- Safe Rust code with no unsafe blocks in application logic
- No network connectivity
- Local-only data storage

---

## Release Notes Template

### Added
- New features

### Changed
- Changes in existing functionality

### Deprecated
- Soon-to-be removed features

### Removed
- Now removed features

### Fixed
- Bug fixes

### Security
- Security improvements

---

## Contributing to Changelog

When making changes:
1. Add entries under `[Unreleased]` section
2. Use categories: Added, Changed, Deprecated, Removed, Fixed, Security
3. Be concise but descriptive
4. Reference issue numbers when applicable: `(#123)`
5. Move items to version sections when releasing
