# Iteration 0022: Combined Training Mode

## 📋 Objectives

Implement the "Combined Training" mode where users must complete code refactoring tasks using both QWERTY typing speed and Vim motion efficiency. This mode represents the bridge between layout transition and advanced editing.

## 🎯 Deliverable

A new training mode featuring:
- Split-screen comparison (Before vs. Goal code).
- Real-time Vim efficiency scoring (Keystrokes used vs. Optimal solution).
- Timed challenges with progressive difficulty.
- Support for "RefactorChallenge" display mode in lessons.

## ✅ Technical Tasks

### 1. Create `CombinedMode` struct
Define the state for the challenge:
- `initial_content`: The starting code.
- `target_content`: The goal state.
- `optimal_keystrokes`: Minimum keys to solve.
- `current_keystrokes`: Tracked user inputs.

### 2. Implementation in `app.rs`
- Add `AppMode::Combined(CombinedMode)`.
- Handle navigation from Dashboard to Combined challenges.

### 3. Efficiency Calculation
Implement logic to compare user commands against an "optimal path" defined in the lesson TOML to generate a score (0-100%).

### 4. UI Layout (Section 4.5 of SPECS.md)
- Render two code blocks (Before/After).
- Display "Mode: NORMAL | Command: ..." at the bottom of the editor.
- Show efficiency percentage in real-time.

## 🎓 Acceptance Criteria

- [ ] Challenge starts with the "Before" state and shows the "Goal".
- [ ] Vim commands successfully modify the "Before" state.
- [ ] Exercise is completed only when "Before" exactly matches "Goal".
- [ ] Efficiency score is calculated and displayed upon completion.
- [ ] ESC menu and restart functions work as expected.

## 📝 Developer Notes

**Estimated Time:** 6-8 hours

**Difficulty:** High. Requires a solid synchronization between the `VimEditor` logic and the challenge validation. Ensure that the "optimal solution" provided in TOML is reachable.
