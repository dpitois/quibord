# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-02-13

### Added
- **Full Lesson Curriculum**
  - Expanded QWERTY training to 10 progressive levels.
  - Expanded Vim training to 20 comprehensive levels covering navigation, editing, text objects, and advanced features.
- **Strict Mode & Cheat Detection**
  - Option to block arrow keys and mouse events in Vim modes to force learning of hjkl motions.
  - Visual and audio feedback when non-Vim navigation is attempted in strict mode.
- **Mechanical Sound Feedback**
  - Authentic mechanical keyboard click sounds for improved immersion.
  - Error and success sound effects.
  - Toggle sound in configuration screen.
- **Combined Training Mode**
  - New mode featuring split-screen refactoring challenges.
  - Mixes QWERTY speed training with Vim efficiency goals.
- **Improved UI & Dashboard**
  - Redesigned main menu with preview panels for each training track.
  - Realistic keyboard widget with accurate key positioning.
  - Advanced statistics visuals and progress tracking.

### Fixed
- Fixed UI corruption on Linux by redirecting library logs (ALSA) to a log file.
- Fixed TOML parsing issues with special characters in lesson definitions.
- Improved cross-platform compatibility for Windows, macOS, and Linux.

## [0.2.0] - 2026-02-10

### Added
- **New Dashboard Redesign**
  - Categorized training tracks (QWERTY, Vim, Combined).
  - Quick-glance progress indicators.
- **Realistic Keyboard Widget**
  - Enhanced visual representation of the QWERTY layout.
- **Advanced Stats System**
  - Detailed performance metrics and error heatmaps.

### Changed
- Refactored lesson management to support independent track levels.

## [0.1.0] - 2026-02-01

### Added
- Initial release of Quibord.
- Basic QWERTY training module.
- Basic Vim navigation and editing support.
- Sandbox mode for free practice.
- persistent statistics and basic configuration.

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
