# AGENTS.md - AZERTY → QWERTY + Vim Trainer

## Project Overview

This repository contains specifications for a Rust TUI application. Currently it holds planning documents; the actual Rust codebase will be created following the specifications in `SPECS.md` and the iteration files in `iterations/`.

**Project Type:** Terminal User Interface (TUI)  
**Language:** Rust (Edition 2021)  
**Framework:** Ratatui + Crossterm  

## Build Commands (when code exists)

```bash
cargo build                    # Build the project
cargo build --release          # Build optimized release
cargo run                      # Run the application
cargo check                    # Check without building
```

## Test Commands

```bash
cargo test                              # Run all tests
cargo test test_name                    # Run a specific test
cargo test models::                     # Run tests for a specific module
cargo test -- --nocapture               # Run with output visible
cargo test test_name -- --nocapture     # Run single test with output
RUST_BACKTRACE=1 cargo test test_name   # Run with backtrace
```

## Lint & Format Commands

```bash
cargo fmt                           # Format code
cargo fmt -- --check                # Check formatting without modifying
cargo clippy                        # Run clippy lints
cargo clippy --all-features -- -D warnings  # Run with all features
cargo fix --allow-staged            # Fix auto-fixable issues
```

## Code Style Guidelines

### Imports Organization

```rust
// 1. Standard library
use std::collections::HashMap;
use std::io;

// 2. External crates
use anyhow::{Context, Result};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use serde::{Deserialize, Serialize};

// 3. Internal modules
use crate::config::Config;
use crate::models::{Lesson, Stats};
```

### Naming Conventions

- **Structs/Enums:** PascalCase (`LessonManager`, `VimMode`)
- **Functions/Methods:** snake_case (`handle_input`, `calculate_wpm`)
- **Constants:** SCREAMING_SNAKE_CASE (`MAX_SESSION_HISTORY`)
- **Modules:** snake_case (`vim_editor`, `text_objects`)
- **Type aliases:** PascalCase (`KeyMapping`)

### Error Handling

```rust
use anyhow::{Context, Result};

pub fn load_lesson(path: &Path) -> Result<Lesson> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read {:?}", path))?;
    
    let lesson: Lesson = toml::from_str(&content)
        .with_context(|| format!("Failed to parse {:?}", path))?;
    
    Ok(lesson)
}
```

### Types & Structs

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub level: u32,
}

/// Calculate WPM (Words Per Minute)
/// A word is defined as 5 characters (average)
pub fn calculate_wpm(chars_typed: usize, seconds: u32) -> f64 {
    let words = chars_typed as f64 / 5.0;
    let minutes = seconds as f64 / 60.0;
    words / minutes
}
```

### Functions

```rust
// Keep functions focused and small (< 50 lines)
pub fn handle_key_event(&mut self, key: KeyEvent) -> Result<Action> {
    match key.code {
        KeyCode::Char('q') => self.quit(),
        KeyCode::Char(c) => self.handle_char(c),
        _ => Ok(Action::None),
    }
}

// Use early returns to reduce nesting
fn validate_lesson(lesson: &Lesson) -> Result<()> {
    if lesson.exercises.is_empty() {
        return Err(anyhow!("Lesson must have at least one exercise"));
    }
    Ok(())
}
```

### Formatting

- Max line length: 100 characters
- Use 4 spaces for indentation
- Trailing commas in multi-line structures
- One blank line between function definitions

## Project Structure

Follow the structure defined in SPECS.md:

```
src/
├── main.rs          # Entry point
├── app.rs           # App state
├── config.rs        # Configuration
├── ui/
│   ├── mod.rs
│   ├── layout.rs
│   └── widgets/     # Reusable UI components
├── modes/           # App modes (screens)
│   ├── dashboard.rs
│   ├── qwerty_lessons.rs
│   └── vim_*.rs
└── models/          # Data structures
    ├── lesson.rs
    ├── stats.rs
    └── vim_state.rs
```

## Testing Guidelines

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_wpm_calculation() {
        let stats = StatsCollector::new();
        let wpm = stats.calculate_wpm(300, 60);
        assert_eq!(wpm, 60.0);
    }
}
```

## Pre-commit Checklist

1. `cargo fmt` - Code is formatted
2. `cargo clippy` - No lint warnings
3. `cargo test` - All tests pass
4. `cargo build --release` - Release builds successfully

## Commit Workflow Guidelines

**IMPORTANT:** I must NEVER commit changes without explicit user authorization.

1. **Propose, don't commit**: After completing work, present a summary of changes and propose a commit message
2. **Wait for approval**: Do not run `git commit` until user explicitly approves
3. **User testing required**: Commits should only happen after user has tested and validated the implementation
4. **Iterative validation**: For each iteration, update only:
   - The iteration file's "Acceptance Criteria" section (checkboxes)
   - The README.md Roadmap (to reflect progress)
   - Wait for user to check boxes after testing

### Pre-commit Checklist

Before proposing a commit, ensure:
1. `cargo fmt` - Code is formatted
2. `cargo clippy` - No lint warnings
3. `cargo test` - All tests pass
4. `cargo build --release` - Release builds successfully
5. User has explicitly approved the commit

## Documentation

- Document all public items with `///`
- Keep SPECS.md updated with architectural changes
- Follow iteration files in `iterations/` for development order
