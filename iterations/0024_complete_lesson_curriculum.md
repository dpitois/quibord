# Iteration 0024: Complete Lesson Curriculum

## 📋 Objectives

Populate the application with the full 30-level curriculum described in the specifications. This transforms the prototype into a fully usable learning tool.

## 🎯 Deliverable

A complete set of TOML files in `data/lessons/`:
- Levels 1-10: QWERTY mastery (Home Row to Code Snippets).
- Levels 11-15: Vim Navigation (hjkl, words, screen, file).
- Levels 16-20: Vim Editing (insert, delete, change, undo).
- Levels 21-25: Vim Text Objects (words, quotes, parens, tags).
- Levels 26-30: Vim Advanced (search, macros, visual mode, challenges).

## ✅ Technical Tasks

### 1. QWERTY Levels Generation
Create 10 levels with 3-5 exercises each, focusing on progressively adding keys.

### 2. Vim Navigation Levels
Create exercises using the `VimNavigation` mode with target 'X' and obstacles.

### 3. Vim Command Levels
Create exercises using the `VimCommand` mode where specific text transformations are required.

### 4. Final Challenges
Implement the refactoring challenges for levels 29-30 to test everything learned.

## 🎓 Acceptance Criteria

- [ ] 30 distinct lesson files exist in the correct directories.
- [ ] Each lesson follows the schema and loads without errors.
- [ ] Exercises are diverse and follow the pedagogical path.
- [ ] All lessons are visible and accessible from the selection screen.

## 📝 Developer Notes

**Estimated Time:** 4-5 hours

**Content Quality:** Focus on real coding patterns for later levels (Rust, JS, HTML). Ensure the difficulty curve is smooth.
