# User Guide

Complete guide for using Quibord (quibord-rs).

## Table of Contents

1. [Getting Started](#getting-started)
2. [Understanding the Interface](#understanding-the-interface)
3. [Training Tracks](#training-tracks)
4. [QWERTY Training](#qwerty-training)
5. [Vim Training](#vim-training)
6. [Combined Training](#combined-training)
7. [Strict Mode & Cheat Detection](#strict-mode--cheat-detection)
8. [Sandbox Mode](#sandbox-mode)
9. [Statistics & Progress](#statistics--progress)
10. [Configuration & Sound](#configuration--sound)
11. [FAQ](#faq)

---

## Getting Started

### First Launch

When you first launch the application, you'll see the redesigned main menu:

Use the **arrow keys** or **hjkl** to navigate between the training cards (QWERTY, Vim, Combined, Sandbox), and **Enter** to select. Each card shows a preview of your progress and the next available lesson.

### Training Tracks

Quibord is organized into three independent tracks:
- **QWERTY Mastery**: Focused strictly on typing speed and accuracy.
- **Vim Mastery**: Focused on learning Vim motions and editing commands.
- **Combined Challenges**: Advanced exercises mixing both skills.

---

## Understanding the Interface

### Keyboard Visualization

The interactive keyboard shows:
- **Green highlight**: The next key you need to press.
- **Red highlight**: Keys you've recently missed (heatmap).
- **Tab**: Toggle the keyboard visibility.

### Audio Feedback

Quibord features mechanical sound effects:
- **Click**: Played on correct keystrokes.
- **Buzzer**: Played on mistakes or blocked keys (Strict Mode).
- **Ding**: Played on exercise completion.

---

## QWERTY Training

### Lesson Structure (10 Levels)

1. **Home Row**: ASDF JKL;
2. **Top Row**: QWERTY UIOP
3. **Bottom Row**: ZXCVB NM
4. **Numbers & Symbols**: The digit row and common code symbols.
5. **AZERTY Problematic Keys**: Specialized practice for `A/Q`, `Z/W`, and `M/;`.
6. **French Words**: Common vocabulary.
7. **Complex French**: Long words and double letters.
8. **Basic Tech Terms**: Keywords like `function`, `const`, `return`.
9. **Advanced Tech Terms**: Complex terms like `asynchronous`, `inheritance`.
10. **Code Snippets**: Real-world multi-line code blocks.

---

## Vim Training

### Curriculum (20 Levels)

- **Navigation (Levels 1-5)**: hjkl, Word motions (w,b,e), Line navigation (0,^,$), Screen navigation (H,M,L), and File navigation (gg, G).
- **Editing (Levels 6-10)**: Insertion modes (i,a,o,I,A,O), Deletion (x,dd,dw), Change (r,cw,cc), Yank/Paste, and Undo/Redo.
- **Text Objects (Levels 11-15)**: Words (iw,aw), Quotes (i",i'), Parentheses, Braces, and Tags (it,at).
- **Advanced (Levels 16-20)**: Search (/), Substitution (:s), Macros (q), Visual Mode (v,V), and Final Challenges.

---

## Combined Training

This mode presents a split-screen view:
- **Left side**: Your current code editor.
- **Right side**: The goal state you need to reach.

You must use Vim commands to refactor the left side until it matches the goal. The system tracks your **efficiency** by comparing your keystrokes to the optimal solution.

---

## Strict Mode & Cheat Detection

To ensure you don't fall back on old habits, enable **Strict Mode** in Configuration:
- **Arrow Keys**: Blocked in all Vim modes.
- **Mouse Clicks**: Blocked for cursor movement.
- **Feedback**: A red warning "STRICT MODE: Use hjkl!" appears, accompanied by an error sound.

---

## Sandbox Mode

Practice freely with your own files:
- **:e [path]**: Open a local file.
- **:w [path]**: Save your progress.
- **Real-time Stats**: WPM and Vim command counts are tracked as you type.

---

## Statistics & Progress

Quibord tracks your journey in detail:
- **WPM & Accuracy**: Per session and lifetime averages.
- **Heatmap**: Identifies exactly which keys cause you the most trouble.
- **Daily Streak**: Stay motivated by practicing every day.

---

## Configuration & Sound

Access the Configuration screen to customize:
- **Theme**: Dracula, Gruvbox, Nord, Monokai, etc.
- **Enable Sound**: Toggle mechanical click sounds.
- **Strict Mode**: Enable/Disable cheat detection.
- **Target Goals**: Adjust your target WPM and accuracy.

---

## FAQ

**Q: Should I use AZERTY or QWERTY in my OS?**
A: Switch your OS to QWERTY. Quibord is designed to help you build muscle memory for the physical keys in their new positions.

**Q: I'm stuck in a Vim mode!**
A: Press **Esc** to return to Normal mode. If you are in a lesson, **Esc** also allows you to return to the menu.

**Q: How are statistics saved?**
A: Data is saved locally in your user profile folder (e.g., `~/.local/share/quibord-rs/stats.json` on Linux).

---

**Happy Typing!** 🚀
