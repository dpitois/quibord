# Iteration 0018: QWERTY Lesson Layout Refinement

## 📋 Objectives

Refine the QWERTY lesson screen to match the layout described in `SPECS.md`, providing a clearer separation between target text and user input.

## 🎯 Deliverable

An updated QWERTY lesson UI featuring:
- Two distinct, boxed areas for "Target Text" and "Your Input".
- A central progress bar located between the typing area and the keyboard.
- Relocation of real-time statistics (WPM, Accuracy, Streak) to the bottom of the screen.
- Better use of vertical space to accommodate the new realistic keyboard widget.

## ✅ Technical Tasks

### 1. Update `render_qwerty_mode` in `app.rs`
Redefine the `main_layout` constraints:
- Header (Lesson Title + Time/Errors): 3 lines
- Target Text Block: Min 5 lines
- User Input Block: Min 5 lines
- Progress Bar: 1-2 lines
- Keyboard: 12 lines
- Statistics Footer: 3 lines

### 2. Implement Dual-Block Rendering
Modify the rendering logic to display the exercise content in the "Target" block and the user's progress in the "Input" block. Ensure the "Target" block highlights the current character.

### 3. Move Statistics to Bottom
Create a dedicated statistics bar at the bottom of the screen showing:
- Current WPM
- Accuracy percentage
- Current typing streak

### 4. Progress Bar Styling
Enhance the progress bar to use a more modern style as suggested in the specs: `[██████████░░░░░░] 60%`.

## 🎓 Acceptance Criteria

- [x] Target text is clearly separated from the input area.
- [x] Visual styling matches the ASCII wireframe in section 4.2 of `SPECS.md`.
- [x] Real-time stats are moved to the footer area.
- [x] Vertical layout is stable and doesn't overflow on standard terminals.

**✅ Itération validée le 13/02/2026**

## 📝 Developer Notes

**Estimated Time:** 2-3 hours

**Focus:** Ensure that the transition between "Target" and "Input" blocks remains fluid and that the cursor position is intuitive for the user.
