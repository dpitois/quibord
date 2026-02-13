# Iteration 0017: Realistic Keyboard Widget

## 📋 Objectives

Completely redesign the `KeyboardWidget` to provide a realistic visual representation of a physical QWERTY keyboard, moving away from the simplistic `[q][w][e]` layout.

## 🎯 Deliverable

A high-fidelity ASCII art keyboard widget that:
- Uses box-drawing characters for individual key borders (`┌─┐`, `│ │`, `└─┘`).
- Implements staggered row offsets (Q-row, A-row, and Z-row offsets).
- Displays variable-sized keys for Tab, Caps Lock, Shift, Enter, and Spacebar.
- Supports an optional AZERTY overlay (showing the AZERTY equivalent in a muted color).
- Provides clear visual feedback for the next key to type and recent errors.

## ✅ Technical Tasks

### 1. Define Precise Key Geometry
Create a mapping of keys to their relative positions and widths in "terminal units".
- Standard key: 5 characters wide (including borders).
- Tab: 7-8 characters.
- Caps: 9-10 characters.
- Shift: 12-14 characters.

### 2. Implement Staggered Row Rendering
Modify the rendering loop to apply specific offsets for each row:
- Row 1 (Numbers): Offset 0
- Row 2 (QWERTY): Offset 2
- Row 3 (ASDF): Offset 4
- Row 4 (ZXCV): Offset 6

### 3. Box-Drawing Integration
Replace simple brackets with a multi-line ASCII representation:
```
 ┌───┐
 │ Q │
 └───┘
```

### 4. AZERTY Overlay Implementation
Add logic to display the AZERTY equivalent character below or next to the QWERTY label when the overlay is enabled.
```
 ┌───┐
 │ Q │
 │(A)│
 └───┘
```

### 5. Color Theme Integration
Update `get_key_style` to apply colors to the borders and labels separately:
- Next key: Success background or bold success foreground.
- Error key: Error background or underlined error foreground.
- AZERTY hint: Muted/Secondary color.

## 🎓 Acceptance Criteria

- [x] Keyboard layout matches the visual "staggering" of a real keyboard.
- [x] Special keys (Tab, Shift, Space) have distinct widths.
- [x] All keys are rendered using box-drawing characters.
- [x] AZERTY overlay is functional and visually distinct from QWERTY labels.
- [x] Highlighting the "next key" is clearly visible and accurate.
- [x] The widget scales or centers itself properly within the provided area.

**✅ Itération validée le 13/02/2026**

## 📚 Resources

- [Unicode Box-drawing characters](https://en.wikipedia.org/wiki/Box-drawing_character)
- [Keyboard Layouts Data](https://github.com/vial-kb/vial-gui)

## 📝 Developer Notes

**Estimated Time:** 4-6 hours

**Focus:** The main challenge is the fixed-width nature of the terminal. Ensure the keyboard isn't too wide for standard 80-column terminals. Consider a "compact" mode without borders if the area is too small.
