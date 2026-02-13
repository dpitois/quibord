# Iteration 0025: Strict Mode & Cheat Detection

## 📋 Objectives

Implement the `strict_mode` logic to force users to use correct Vim motions. This prevents users from falling back to standard arrow key navigation or mouse usage during Vim lessons.

## 🎯 Deliverable

A "Strict Mode" feature that:
- Can be toggled in Configuration.
- Intercepts and blocks standard arrow keys in Vim modes.
- Blocks mouse events if they move the cursor.
- Displays a discrete warning (e.g., "Use hjkl!") when a blocked key is pressed.

## ✅ Technical Tasks

### 1. Update `VimConfig` handling
Ensure the `strict_mode` flag is correctly loaded and available in the app state.

### 2. Input Interceptor
Modify `App::handle_key_event` to check for arrow keys (`KeyCode::Up`, `Down`, etc.).
If `strict_mode` is ON and mode is `Vim`: drop the event.

### 3. Visual Warning
Update the UI to show a temporary red indicator or toast message when a "cheat" attempt is detected.

### 4. Progress Penalties (Optional)
Consider adding a small time penalty or marking the command as "inefficient" if the user tries to use standard shortcuts.

## 🎓 Acceptance Criteria

- [ ] Arrow keys work normally in QWERTY lessons.
- [ ] Arrow keys are blocked in Vim lessons when Strict Mode is ON.
- [ ] A message "Use hjkl!" appears when arrows are pressed in strict mode.
- [ ] Mouse clicks cannot be used to move the cursor in Vim editor area during lessons.

## 📝 Developer Notes

**Estimated Time:** 2 hours

**Focus:** Be helpful, not annoying. The warning should be discrete enough not to break the user's flow but firm enough to discourage bad habits.
