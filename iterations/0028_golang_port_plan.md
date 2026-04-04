# Quibord Go Port Implementation Plan

## Background & Motivation
The `quibord` project currently has implementations in Rust (`quibord-rs`) and .NET 10 (`quibord-net`). Adding a Go port (`quibord-go`) expands the project's cross-platform capabilities, provides a native executable alternative with different performance characteristics, and serves as an educational exercise in translating a complex TUI architecture to Go's ecosystem.

## Scope & Impact
- **Scope**: Create a new standalone application in a new `quibord-go` directory, aiming for functional parity with existing implementations.
- **Impact**: No impact on the existing `quibord-rs` and `quibord-net` codebases. A new build script (`build-go.sh`) will be added to the project root.

## Proposed Solution
- **Language**: Go 1.22+
- **TUI Framework**: `github.com/charmbracelet/bubbletea` (Model-Update-View architecture).
- **Styling**: `github.com/charmbracelet/lipgloss` for UI components, colors, and layout.
- **Data Serialization**: `github.com/pelletier/go-toml/v2` for configuration and lesson files.
- **Architecture**:
  - `cmd/quibord/`: Application entry point.
  - `internal/models/`: Domain models for lessons, configuration, and statistics.
  - `internal/data/`: Logic to load and parse TOML/JSON files from `../quibord-rs/data/` or equivalent shared location.
  - `internal/engine/`: Core logic for QWERTY and Vim parsing/tracking.
  - `internal/ui/`: Bubble Tea models for screens (Dashboard, QWERTY, Vim, etc.) and components (Keyboard, Cheatsheet).

## Alternatives Considered
- **tview / tcell**: Considered for standard widget-based UI, but rejected in favor of Bubble Tea because Bubble Tea's functional Elm-like approach provides much better flexibility for rendering highly custom and responsive widgets like the real-time visual keyboard and typing progress.

## Implementation Plan

### Step 0: Save Plan
- Copy this approved plan to `iterations/0028_golang_port_plan.md` to keep a permanent record of the iteration.

### Step 1: Project Setup and Core Models
- Initialize Go module `github.com/yourusername/quibord/quibord-go` in the `quibord-go` directory.
- Define domain structs in `internal/models` for `Lesson`, `Config`, `Stats`, and `UserProgress`.
- Implement data loading functions in `internal/data` using `go-toml/v2` to read the shared TOML files.
- Write unit tests for data parsing.

### Step 2: Bubble Tea Foundation & Dashboard
- Implement the root Bubble Tea model and `main.go`.
- Define global styles using Lipgloss in `internal/ui/styles`.
- Build the `Dashboard` screen (menu selection, navigation state).
- Handle global keybindings (quit, help).

### Step 3: QWERTY Engine & UI
- Port the typing logic (`QwertyEngine`): WPM, accuracy calculation, error tracking.
- Implement the `Keyboard` UI component, ensuring keys highlight correctly based on the target text and user errors.
- Build the `QwertyScreen` for typing lessons.
- Add engine unit tests.

### Step 4: Vim Engine & UI
- Port the `VimEngine` to track Vim modes (Normal, Insert, Visual) and commands.
- Implement Vim text object resolution and command execution state.
- Build the `VimScreen` and `VimLessonScreen` UI components, including the `Cheatsheet` component.
- Add engine unit tests for Vim motions and text object resolution.

### Step 5: Final Modes, Persistence & Polish
- Implement `StatsScreen` and persist user progress to disk in `internal/data`.
- Build `Combined` and `Sandbox` modes.
- Implement application-wide configuration loading.
- Create `build-go.sh` in the project root to generate cross-platform binaries.

## Verification
- Run `go test ./...` to ensure core engines (QWERTY, Vim) and parsers behave correctly.
- Launch the application and manually verify navigation, typing responsiveness, and correct rendering of the keyboard and Vim commands.

## Migration & Rollback
- Since `quibord-go` is isolated in its own directory, a rollback simply entails removing the directory and removing `build-go.sh`. It does not affect any existing workflows for Rust or .NET developers.
