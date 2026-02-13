# Iteration 0025: Strict Mode & Cheat Detection

## 📋 Objectives

Implement the `strict_mode` logic to force users to use correct Vim motions. This prevents users from falling back to standard arrow key navigation or mouse usage during Vim lessons.

## 🎯 Deliverable

A "Strict Mode" feature that:
- [x] Can be toggled in Configuration.
- [x] Intercepts and blocks standard arrow keys in Vim modes (Vim Lesson, Combined, Sandbox).
- [x] Blocks mouse events (clicks and drags) in Vim modes when strict mode is ON.
- [x] Displays a discrete warning ("STRICT MODE: Use hjkl to navigate!") when a blocked key or mouse event is detected.

## ✅ Technical Tasks

### 1. Update `VimConfig` handling
- [x] Ensure the `strict_mode` flag is correctly loaded and available in the app state.
- [x] Pass `strict_mode` state to `VimLessonMode`, `CombinedMode`, and `SandboxMode`.

### 2. Input Interceptor
- [x] Modify `handle_key_event` in all Vim-related modes to block arrow keys, PageUp/Down, Home, and End.
- [x] Modify `App::run` event loop to intercept and block mouse click/drag events.

### 3. Visual Warning
- [x] Update the UI (footer) to show a temporary red indicator when a "cheat" attempt is detected.

### 4. Progress Penalties (Optional)
- [ ] Consider adding a small time penalty or marking the command as "inefficient" if the user tries to use standard shortcuts. (Decided to keep it informative for now to avoid frustration).

## 🎓 Acceptance Criteria

- [x] Arrow keys work normally in QWERTY lessons.
- [x] Arrow keys are blocked in Vim lessons when Strict Mode is ON.
- [x] A message "STRICT MODE: Use hjkl!" appears when arrows are pressed in strict mode.
- [x] Mouse clicks cannot be used to move the cursor in Vim editor area during lessons.

## 📝 Developer Notes

**Status:** Completed. The implementation effectively blocks non-Vim navigation while providing immediate audio and visual feedback. All modes (Lesson, Combined, Sandbox) respect the strict mode setting.
