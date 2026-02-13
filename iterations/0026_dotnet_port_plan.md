# Iteration 0026: .NET 10 & Spectre.Console Porting Plan

## 📋 Objectives

Experiment with porting the Quibord application from Rust (Ratatui) to .NET 10 using **Spectre.Console**. This iteration focuses on defining the architecture and the migration path for core features while leveraging modern C# 14 features.

## 🎯 Deliverable

A comprehensive implementation plan and project structure for `quibord-net`:
- [x] Solution architecture (.NET 10 Solution with multiple projects).
- [x] Data migration strategy (TOML lessons and JSON stats).
- [x] Core Logic porting (Typing Engine, Vim Engine, WPM calculation).
- [x] TUI Layer implementation (Spectre.Console Layouts and Widgets).

## ✅ Technical Tasks

### 1. Solution Setup & Architecture
- [x] Create a new directory `quibord-net/`.
- [x] Initialize a .NET 10 solution with modular projects.
- [x] Set up Central Package Management (CPM).

### 2. Data Layer Porting
- [x] Implement TOML deserialization for `Lesson` and `Exercise`.
- [x] Replicate `LessonManager` and `ConfigManager`.
- [x] Implement `StatsManager` with JSON persistence.

### 3. Core Engine (The "Brain")
- [x] Port `QwertyEngine` (typing validation, stats).
- [x] Port `VimEngine` (Modes, basic motions, editing).
- [x] Implement `TextObjectFinder` (iw, i", etc.).
- [ ] Implement advanced Vim features: Visual Mode, Search (/), Command parsing (:), and Macros (q).
- [x] Replicate WPM and accuracy formulas.

### 4. UI Layer (Spectre.Console)
- [x] Design all main screens (Dashboard, Selection, Config, Stats).
- [x] Implement `KeyboardWidget` with Heatmap support.
- [ ] Add AZERTY overlay support to `KeyboardWidget`.
- [x] Create live `Qwerty` and `Vim` lesson displays.
- [ ] Implement dynamic resizing warnings.

### 5. Final Polish
- [ ] Refine `CombinedMode` hybrid input handling.
- [x] Port color themes and exit modal.
- [x] Refine terminal cleanup.

## 🎓 Acceptance Criteria

- [x] .NET Solution builds and runs.
- [x] Existing Rust TOML lessons are correctly parsed.
- [x] Vim motions and text objects work accurately.
- [ ] Visual selection and search function exactly like the Rust version.
- [x] Statistics are persisted and visualized.

## 📝 Developer Notes

**Status:** In Progress (Final Parity Phase). We are now porting the remaining "Power User" features from the Rust version to achieve 100% feature parity (excluding audio).
