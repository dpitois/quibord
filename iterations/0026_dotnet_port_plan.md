# Iteration 0026: .NET 10 & Spectre.Console Porting Plan

## 📋 Objectives

Experiment with porting the Quibord application from Rust (Ratatui) to .NET 10 using **Spectre.Console**. This iteration focuses on defining the architecture and the migration path for core features while leveraging modern C# 14 features.

## 🎯 Deliverable

A comprehensive implementation plan and project structure for `quibord-dotnet`:
- [ ] Solution architecture (.NET 10 Solution with multiple projects).
- [ ] Data migration strategy (TOML lessons and JSON stats).
- [ ] Core Logic porting (Vim Engine, WPM calculation).
- [ ] TUI Layer implementation (Spectre.Console Layouts and Widgets).

## ✅ Technical Tasks

### 1. Solution Setup & Architecture
- [ ] Create a new directory `quibord-dotnet/`.
- [ ] Initialize a .NET 10 solution with the following projects:
    - `Quibord.Core`: Domain models, interfaces, and pure logic.
    - `Quibord.Data`: File IO, TOML parsing (using Tomlyn), and persistence.
    - `Quibord.Cli`: The main TUI application using Spectre.Console.

### 2. Data Layer Porting
- [ ] Implement TOML deserialization for `Lesson` and `Exercise` models.
- [ ] Replicate the `LessonManager` logic to load lessons from the existing `data/lessons` directory.
- [ ] Implement `StatsManager` using `System.Text.Json` for progress tracking.

### 3. Core Engine (The "Brain")
- [ ] Port `VimState` and the Vim command processor.
- [ ] Implement `WpmTracker` and efficiency score logic.
- [ ] Translate typing validation logic (correct/error detection).

### 4. UI Layer (Spectre.Console)
- [x] Design the Dashboard using Spectre `Layout` and `Panel`.
- [x] Implement screens for Help and About.
- [x] Implement Lesson Selection screen with filtering.
- [ ] Implement a custom `KeyboardWidget` using Spectre's `Canvas` or `Table`.
- [ ] Create the `TypingArea` and `VimEditor` live displays.
- [ ] Implement the Input Loop (non-blocking read with `AnsiConsole`).

### 5. Audio & Polish
- [ ] Integrate a cross-platform audio library (e.g., `NetCoreAudio`).
- [ ] Port color themes (Dracula, Monokai) to Spectre `Color` definitions.

## 🎓 Acceptance Criteria

- [ ] .NET Solution builds and runs.
- [ ] Existing Rust TOML lessons are correctly parsed and displayed in the new CLI.
- [ ] Basic Vim motions (hjkl) work in a proof-of-concept editor area.
- [ ] WPM and Accuracy are calculated correctly according to the original Rust formulas.

## 📝 Developer Notes

**Status:** Planning. This port aims to verify if Spectre.Console can provide a similar level of performance and "feel" compared to Ratatui. Key challenges include the difference in event loop handling (Spectre is more synchronous/procedural by default) and replicating the exact Vim behavior.
