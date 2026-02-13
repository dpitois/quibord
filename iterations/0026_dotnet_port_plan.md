# Iteration 0026: .NET 10 & Spectre.Console Porting Plan

## 📋 Objectives

Experiment with porting the Quibord application from Rust (Ratatui) to .NET 10 using **Spectre.Console**. This iteration focuses on defining the architecture and the migration path for core features while leveraging modern C# 14 features.

## 🎯 Deliverable

A comprehensive implementation plan and project structure for `quibord-dotnet`:
- [x] Solution architecture (.NET 10 Solution with multiple projects).
- [x] Data migration strategy (TOML lessons and JSON stats).
- [x] Core Logic porting (Typing Engine, WPM calculation).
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
- [ ] Implement `StatsManager` using `System.Text.Json` for progress tracking.

### 3. Core Engine (The "Brain")
- [x] Port `QwertyEngine` logic (typing validation, real-time stats).
- [ ] Port `VimState` and the Vim command processor.
- [x] Replicate WPM and accuracy calculation formulas.

### 4. UI Layer (Spectre.Console)
- [x] Design the Dashboard using Spectre `Layout` and `Panel`.
- [x] Implement screens for Help, About, and Configuration.
- [x] Implement Lesson Selection screen with filtering.
- [x] Implement a custom `KeyboardWidget` inheriting from `Renderable`.
- [x] Create the `QwertyScreen` with live text highlighting.
- [ ] Create the `VimEditor` live display.
- [x] Implement the Application State Machine and Input Loop.

### 5. Audio & Polish
- [ ] Integrate a cross-platform audio library (e.g., `NetCoreAudio`).
- [x] Port color themes (Dracula, Monokai, Nord, Gruvbox) to Spectre `Color` definitions.
- [x] Implement exit confirmation modal.
- [ ] Refine Alternate Screen Buffer support for clean terminal exit.

## 🎓 Acceptance Criteria

- [x] .NET Solution builds and runs.
- [x] Existing Rust TOML lessons are correctly parsed and displayed.
- [ ] Basic Vim motions (hjkl) work in a proof-of-concept editor area.
- [x] WPM and Accuracy are calculated correctly according to the original Rust formulas.

## 📝 Developer Notes

**Status:** In Progress. The UI and QWERTY training mode are substantially complete. The project structure is clean and follows .NET conventions. The next major challenge is the Vim engine and handling complex text object transformations in C#.
