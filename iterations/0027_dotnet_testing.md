# Iteration 0027: .NET 10 Testing Infrastructure & Core Coverage

## 📋 Objectives

Establish a robust testing environment for the .NET port of Quibord. The goal is to reach or exceed the test coverage of the original Rust project, specifically focusing on the core engines and data management logic.

## 🎯 Deliverable

- [x] A new project `Quibord.Tests` added to the solution.
- [x] Comprehensive unit tests for `QwertyEngine`.
- [x] Comprehensive unit tests for `VimEngine` (Motions, Editing, Macros).
- [x] Unit tests for `TextObjectFinder`.
- [x] Integration tests for `LessonManager` and `ConfigManager`.

## ✅ Technical Tasks

### 1. Test Project Setup
- [x] Create `quibord-net/Quibord.Tests/` project using **xUnit**.
- [x] Add **FluentAssertions** for more readable assertions.
- [x] Configure `Directory.Packages.props` with testing dependencies.
- [x] Reference `Quibord.Core` and `Quibord.Data` in the test project.

### 2. Core Engine Tests (The "Brain")
- [x] **QwertyEngineTests**:
    - [x] Validation of correct/incorrect typing.
    - [x] Accuracy and WPM calculation formulas.
    - [x] Exercise progression logic.
- [x] **VimEngineTests**:
    - [x] Basic motions (h, j, k, l, w, b, e, 0, $).
    - [x] Insert/Normal mode transitions.
    - [x] Editing commands (x, d, c, p).
    - [x] Advanced motions (gg, G, d$, c0).
    - [x] Macro recording and playback consistency.
    - [x] Undo/Redo stack integrity.
- [x] **TextObjectFinderTests**:
    - [x] Finding word objects (iw, aw).
    - [x] Finding quote/bracket objects (i", a(, etc.).

### 3. Data & Utilities Tests
- [x] **LessonManagerTests**:
    - [x] TOML parsing of real lesson files.
    - [x] Category-based filtering.
- [x] **ConfigManagerTests**:
    - [x] Persistence of settings.
    - [x] Default values fallback.
- [x] **StatsManagerTests**:
    - [x] JSON serialization of sessions.
    - [x] Calculation of global statistics from session history.

## 🎓 Acceptance Criteria

- [x] `dotnet test` passes with all tests green.
- [x] Every major feature ported in Iteration 0026 has at least one associated unit test.
- [x] Mocking or temporary files are used to ensure tests don't pollute real user data.

## 📝 Developer Notes

**Strategy:** We will use **xUnit** as the primary test runner. For the `VimEngine`, we'll implement "Theory" tests to run the same command sequences against different initial states to ensure robustness.
