# Contributing to AZERTY → QWERTY + Vim Trainer

Thank you for your interest in contributing! This document provides guidelines and instructions for contributing to this project.

## Table of Contents

1. [Code of Conduct](#code-of-conduct)
2. [Getting Started](#getting-started)
3. [Development Setup](#development-setup)
4. [How to Contribute](#how-to-contribute)
5. [Coding Standards](#coding-standards)
6. [Testing](#testing)
7. [Documentation](#documentation)
8. [Commit Messages](#commit-messages)
9. [Pull Request Process](#pull-request-process)
10. [Reporting Issues](#reporting-issues)

---

## Code of Conduct

This project welcomes contributors from all backgrounds. We expect everyone to:

- Be respectful and inclusive
- Accept constructive criticism gracefully
- Focus on what's best for the community
- Show empathy towards others

## Getting Started

### Prerequisites

- **Rust** 1.70 or higher
- **Git** for version control
- A terminal with Unicode support

### Familiarize Yourself

1. Read the [README.md](../README.md) for project overview
2. Review the [User Guide](USER_GUIDE.md) to understand features
3. Check [SPECS.md](../SPECS.md) for architecture details
4. Look at [iterations/](../iterations/) for development history

## Development Setup

### 1. Fork and Clone

```bash
# Fork the repository on GitHub, then:
git clone https://github.com/YOUR_USERNAME/azerty-trainer.git
cd azerty-trainer/azerty-to-qwerty-tui
```

### 2. Build the Project

```bash
# Development build
cargo build

# Or run directly
cargo run
```

### 3. Run Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output visible
cargo test -- --nocapture

# Run with backtrace on failure
RUST_BACKTRACE=1 cargo test
```

### 4. Check Code Quality

```bash
# Format code
cargo fmt

# Check formatting without modifying
cargo fmt -- --check

# Run Clippy lints
cargo clippy

# Run with all features
cargo clippy --all-features -- -D warnings

# Fix auto-fixable issues
cargo fix --allow-staged
```

## How to Contribute

### Types of Contributions

- **Bug fixes** - Fix reported issues
- **New features** - Add functionality
- **Documentation** - Improve docs, fix typos
- **Performance** - Optimize code
- **Tests** - Add test coverage
- **Translations** - Translate documentation
- **Lessons** - Add new QWERTY or Vim lessons

### Finding Issues

- Check [GitHub Issues](https://github.com/yourusername/azerty-trainer/issues)
- Look for labels: `good first issue`, `help wanted`, `bug`
- Comment on an issue before starting work

### Creating New Lessons

Lessons are defined in TOML format. See existing lessons in `data/lessons/`:

```toml
id = "lesson_11"
level = 11
title = "Vim Navigation Basics"
description = "Learn hjkl movement"
category = "vim"
tags = ["navigation", "basics"]

[[exercises]]
id = "ex1"
type = "vim"
description = "Navigate to line 3"
initial_state = """
Line 1
Line 2
Line 3
"""
commands = ["jj", "j"]
hints = ["Move down", "Move down again"]
```

## Coding Standards

### Rust Style Guidelines

We follow the [Rust Style Guide](https://doc.rust-lang.org/style-guide/) and [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

### Code Organization

```rust
// 1. Standard library
use std::collections::HashMap;
use std::io;

// 2. External crates (alphabetically)
use anyhow::{Context, Result};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
};
use serde::{Deserialize, Serialize};

// 3. Internal modules
use crate::config::Config;
use crate::models::{Lesson, Stats};
```

### Naming Conventions

- **Structs/Enums**: PascalCase (`LessonManager`, `VimMode`)
- **Functions/Methods**: snake_case (`handle_input`, `calculate_wpm`)
- **Constants**: SCREAMING_SNAKE_CASE (`MAX_SESSION_HISTORY`)
- **Modules**: snake_case (`vim_editor`, `text_objects`)
- **Type aliases**: PascalCase (`KeyMapping`)
- **Variables**: snake_case (`user_input`)

### Error Handling

Use `anyhow` for error handling:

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

### Function Guidelines

- Keep functions focused and small (< 50 lines)
- Use early returns to reduce nesting
- Document public functions with `///`
- Include examples in documentation when helpful

```rust
/// Calculate WPM (Words Per Minute)
/// A word is defined as 5 characters (average)
/// 
/// # Example
/// ```
/// let wpm = calculate_wpm(300, 60); // Returns 60.0
/// ```
pub fn calculate_wpm(chars_typed: usize, seconds: u32) -> f64 {
    let words = chars_typed as f64 / 5.0;
    let minutes = seconds as f64 / 60.0;
    words / minutes
}
```

### Comments

- Use `//` for inline comments
- Use `///` for documentation comments
- Use `//!` for module-level documentation
- Keep comments concise and helpful

### Formatting

- Max line length: 100 characters
- Use 4 spaces for indentation
- Trailing commas in multi-line structures
- One blank line between function definitions

## Testing

### Test Organization

Tests are located in `src/` files using `#[cfg(test)]` modules:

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

    #[test]
    fn test_error_handling() {
        let result = load_lesson(Path::new("nonexistent.toml"));
        assert!(result.is_err());
    }
}
```

### Test Categories

1. **Unit tests** - Test individual functions
2. **Integration tests** - Test component interactions
3. **UI tests** - Test widget rendering

### Running Tests

```bash
# Run all tests
cargo test

# Run tests for specific module
cargo test models::

# Run with backtrace
cargo test -- --nocapture
```

## Documentation

### Required Documentation

- All public items must have doc comments (`///`)
- Complex algorithms need explanation
- Update README.md for user-facing changes
- Update CHANGELOG.md for all changes

### Documentation Style

```rust
/// Brief description of the function
///
/// More detailed explanation if needed. Can include
/// multiple paragraphs.
///
/// # Arguments
///
/// * `param1` - Description of parameter
/// * `param2` - Description of parameter
///
/// # Returns
///
/// Description of return value
///
/// # Examples
///
/// ```
/// let result = function_name(arg1, arg2);
/// assert_eq!(result, expected);
/// ```
///
/// # Errors
///
/// Description of error conditions
pub fn function_name(param1: Type1, param2: Type2) -> Result<ReturnType> {
    // implementation
}
```

## Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
```

### Types

- **feat**: New feature
- **fix**: Bug fix
- **docs**: Documentation only
- **style**: Code style (formatting, no logic change)
- **refactor**: Code refactoring
- **perf**: Performance improvement
- **test**: Adding or fixing tests
- **chore**: Build process, dependencies

### Examples

```
feat(qwerty): add lesson 11 for number row

fix(vim): correct hjkl movement in visual mode

docs(readme): update installation instructions

test(stats): add tests for accuracy calculation

refactor(ui): simplify keyboard widget rendering
```

## Pull Request Process

### Before Submitting

1. **Update documentation**
   - Add/update doc comments
   - Update README.md if needed
   - Update CHANGELOG.md under `[Unreleased]`

2. **Run quality checks**
   ```bash
   cargo fmt
   cargo clippy
   cargo test
   cargo build --release
   ```

3. **Write clear commit messages**

### PR Guidelines

1. **Create a feature branch**
   ```bash
   git checkout -b feature/my-feature
   ```

2. **Make focused changes**
   - One feature/fix per PR
   - Keep changes reasonably sized

3. **Fill out the PR template**
   - Describe what changed
   - Explain why
   - Reference related issues

4. **Request review**
   - Wait for maintainer review
   - Address feedback promptly
   - Be open to suggestions

### PR Template

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Refactoring
- [ ] Performance improvement

## Testing
- [ ] Tests pass locally
- [ ] Added tests for new functionality
- [ ] Manually tested UI changes

## Checklist
- [ ] Code follows style guidelines
- [ ] Self-review completed
- [ ] Documentation updated
- [ ] CHANGELOG.md updated
```

## Reporting Issues

### Bug Reports

Include:

- **OS and version** (e.g., Ubuntu 22.04, macOS 14)
- **Terminal emulator** (e.g., Alacritty 0.12, iTerm2 3.4)
- **Rust version** (`rustc --version`)
- **Application version** (from header or `cargo --version`)
- **Steps to reproduce**
- **Expected behavior**
- **Actual behavior**
- **Screenshots** if applicable
- **Additional context**

### Feature Requests

Include:

- **Use case** - Why is this feature needed?
- **Proposed solution** - How should it work?
- **Alternatives** - Other approaches considered
- **Additional context** - Mockups, examples

### Security Issues

For security vulnerabilities, please email directly instead of opening a public issue.

---

## Questions?

- Open a [GitHub Discussion](https://github.com/yourusername/azerty-trainer/discussions)
- Comment on relevant issues
- Check existing documentation

## Recognition

Contributors will be acknowledged in:
- CHANGELOG.md
- Release notes
- CONTRIBUTORS.md (if created)

Thank you for contributing to AZERTY → QWERTY + Vim Trainer! 🎉
