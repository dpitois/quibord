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
- [x] Initialize a .NET 10 solution with the following projects:
    - `Quibord.Core`: Domain models, interfaces, and pure logic.
    - `Quibord.Data`: File IO, TOML parsing (using Tomlyn), and persistence.
    - `Quibord.Cli`: The main TUI application using Spectre.Console.
- [x] Set up Central Package Management (CPM) via `Directory.Packages.props`.

### 2. Data Layer Porting
- [x] Implement TOML deserialization for `Lesson` and `Exercise` models.
- [x] Replicate the `LessonManager` logic to load lessons from the existing `quibord-rs/data/lessons` directory.
- [x] Implement `ConfigManager` for persistence in `data/config.toml`.
- [x] Implement `StatsManager` using `System.Text.Json` for progress tracking.

### 3. Core Engine (The "Brain")
- [x] Port `QwertyEngine` logic (typing validation, real-time stats).
- [x] Port `VimState` and the Vim command processor (`VimEngine`).
- [x] Implement `TextObjectFinder` for advanced Vim motions (`w`, `b`, `e`) and objects (`iw`, `i"`, etc.).
- [x] Replicate WPM and accuracy calculation formulas.

### 4. UI Layer (Spectre.Console)
- [x] Design the Dashboard using Spectre `Layout` and `Panel`.
- [x] Implement screens for Help, About, Configuration, and Statistics.
- [x] Implement Lesson Selection screen with filtering.
- [x] Implement a custom `KeyboardWidget` inheriting from `Renderable` (including Heatmap mode).
- [x] Create the `QwertyScreen` with live text highlighting.
- [x] Create the `VimEditor` and `VimLesson` screens.
- [x] Implement the Application State Machine and Input Loop.

### 5. Audio & Polish
- [ ] Audio support (Discarded for this experiment to avoid complex native dependencies on Linux).
- [x] Port color themes (Dracula, Monokai, Nord, Gruvbox) to Spectre `Color` definitions.
- [x] Implement exit confirmation modal.
- [x] Refine terminal cleanup and error handling.

## 🎓 Acceptance Criteria

- [x] .NET Solution builds and runs.
- [x] Existing Rust TOML lessons are correctly parsed and displayed.
- [x] Basic and advanced Vim motions work in the editor and lesson modes.
- [x] WPM and Accuracy are calculated correctly according to the original Rust formulas.
- [x] Statistics are persisted and visualized (Activity Chart, Heatmap).

## 📝 Developer Notes

**Status:** Completed. The experiment is a success. Spectre.Console proved to be an excellent candidate for porting a Ratatui-based application to .NET. The performance is fluid, and the code is highly maintainable thanks to the modular solution structure. The Vim engine is robust, handling modes, motions, and text objects accurately.
