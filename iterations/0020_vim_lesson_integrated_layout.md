# Iteration 0020: Vim Lesson Integrated Layout

## 📋 Objectives

Improve the Vim lesson interface to be more integrated and educational, moving away from the strict 70/30 split.

## 🎯 Deliverable

An updated Vim lesson UI that:
- Displays the objective and instructions at the top of the exercise area.
- Integrates the Vim editor and target information into a more fluid layout.
- Provides a better-structured cheat sheet at the bottom.
- Shows real-time command feedback in a more prominent way.

## ✅ Technical Tasks

### 1. Redesign `render_vim_mode` in `app.rs`
Change the layout to a single column for instructions and editor when appropriate, or a more balanced split.
- Top: Instruction Block (Clear goal/task).
- Center: Vim Editor (The code area).
- Bottom: Structured Cheat Sheet (Grouped by category: Nav, Edit, Objects).

### 2. Enhance Instruction Display
Make the task description and hints more prominent, perhaps using a different background or border style to distinguish them from the editor code.

### 3. Command Buffer Visualization
Implement a clear visual feedback for the Vim command buffer (e.g., showing `d...` while waiting for a motion) as specified in section 4.4.

### 4. Improved Cheat Sheet
Group the cheat sheet commands by category instead of a single line of text:
- Nav: hjkl, w, b, gg, G
- Edit: i, a, d, c, y, p
- Objects: iw, i", i{

## 🎓 Acceptance Criteria

- [x] Vim lesson UI matches the mockups in sections 4.3 and 4.4 of `SPECS.md`.
- [x] Instructions are easy to read and always visible.
- [x] Cheat sheet is better organized and context-aware.
- [x] Command feedback (the buffer) is clearly visible during multi-key commands.

**✅ Itération validée le 13/02/2026**

## 📝 Developer Notes

**Estimated Time:** 3-4 hours

**Focus:** The goal is to make the learning experience "frictionless". The user should never have to look away from the editor to remember basic commands.
