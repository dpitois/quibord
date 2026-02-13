# User Guide

Complete guide for using Quibord (quibord-rs).

## Table of Contents

1. [Getting Started](#getting-started)
2. [Understanding the Interface](#understanding-the-interface)
3. [QWERTY Training](#qwerty-training)
4. [Vim Training](#vim-training)
5. [Sandbox Mode](#sandbox-mode)
6. [Statistics & Progress](#statistics--progress)
7. [Configuration](#configuration)
8. [Tips for Success](#tips-for-success)
9. [Troubleshooting](#troubleshooting)
10. [FAQ](#faq)

---

## Getting Started

### First Launch

When you first launch the application, you'll see the main menu with several options:

```
┌─────────────────────────────────────────────────────────────┐
│  Quibord                          v0.1.0                    │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  > QWERTY Training                                          │
│    Vim Training                                             │
│    Sandbox Mode                                             │
│    Statistics                                               │
│    Configuration                                            │
│    Quit                                                     │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

Use the **arrow keys** or **hjkl** to navigate, **Enter** to select.

### Starting Your First Lesson

1. Select **QWERTY Training** from the main menu
2. Choose **Lesson 1: Home Row** 
3. Follow the on-screen instructions
4. Type the text as accurately as possible

---

## Understanding the Interface

### Header Bar

The top bar displays:
- **Lesson title** - Current lesson name
- **WPM** - Words Per Minute (real-time)
- **Accuracy** - Percentage of correct keystrokes
- **Progress** - Exercise completion (e.g., 3/10)

### Target Text Area

Shows the text you need to type:
- Characters you've typed correctly appear in green
- Mistakes appear in red
- The next character to type is highlighted in yellow

### Keyboard Visualization

```
┌─────────────────────────────────────────────────────────────────────┐
│  `  1  2  3  4  5  6  7  8  9  0  -  =  ←                          │
│  ⇥  Q  W  E  R  T  Y  U  I  O  P  [  ]  \                          │
│  ⇪  A  S  D  F  G  H  J  K  L  ;  '  ↵                             │
│  ⇧  Z  X  C  V  B  N  M  ,  .  /  ⇧                                │
└─────────────────────────────────────────────────────────────────────┘
```

- **Green highlight** - Next key to press
- **Red highlight** - Keys where you've made mistakes
- Toggle with **Tab** key

### Footer / Status Bar

Shows available commands and contextual help:
- `[↑↓] Navigate` - Navigation keys
- `[Enter] Select` - Select item
- `[Tab] Toggle Keyboard` - Show/hide keyboard
- `[?] Help` - Show help
- `[q] Quit` - Exit application

---

## QWERTY Training

### Lesson Structure

QWERTY lessons progress from basic to advanced:

**Level 1: Home Row**
- Keys: `a s d f j k l ;`
- Focus: Finger positioning
- Exercise: `asdf jkl; asdf jkl;`

**Level 2: Top Row Introduction**
- Keys: `q w e r t y u i o p`
- Focus: Reaching up from home row

**Level 3: Bottom Row Introduction**
- Keys: `z x c v b n m , . /`
- Focus: Reaching down from home row

**Levels 4-5: Problematic Keys**
- Focus: Keys that differ most from AZERTY
- Practice: `a↔q`, `z↔w`, `m`, numbers

**Levels 6-10: Code Snippets**
- Real programming code
- Special characters: `{} [] () <> @ # $`

### Training Tips

1. **Always look at the screen, not your keyboard**
2. **Use the visual keyboard overlay** to find keys
3. **Focus on accuracy first, speed second**
4. **Practice daily** - 15-20 minutes recommended
5. **Don't skip levels** - Each builds on the previous

---

## Vim Training

### Navigation (Levels 1-5)

Master movement before anything else:

| Command | Description |
|---------|-------------|
| `h` | Move left |
| `j` | Move down |
| `k` | Move up |
| `l` | Move right |
| `w` | Next word |
| `b` | Previous word |
| `e` | End of word |
| `gg` | Go to first line |
| `G` | Go to last line |
| `0` | Start of line |
| `$` | End of line |

### Basic Editing (Levels 6-10)

| Command | Description |
|---------|-------------|
| `i` | Insert before cursor |
| `a` | Append after cursor |
| `o` | Open new line below |
| `x` | Delete character |
| `dd` | Delete line |
| `dw` | Delete word |
| `yy` | Yank (copy) line |
| `p` | Paste after |
| `u` | Undo |
| `Ctrl+r` | Redo |

### Text Objects (Levels 11-15)

Text objects work with commands like `d` (delete), `c` (change), `y` (yank):

| Command | Description |
|---------|-------------|
| `iw` | Inside word |
| `aw` | Around word |
| `i"` | Inside quotes |
| `a"` | Around quotes |
| `i'` | Inside single quotes |
| `i{` | Inside braces |
| `a{` | Around braces |
| `i(` | Inside parentheses |
| `it` | Inside HTML tag |

Examples:
- `ciw` - Change inside word
- `di"` - Delete inside quotes
- `ya{` - Yank around braces

### Advanced (Levels 16-20)

| Command | Description |
|---------|-------------|
| `/pattern` | Search forward |
| `?pattern` | Search backward |
| `n` | Next match |
| `N` | Previous match |
| `*` | Search word under cursor |
| `:%s/old/new/g` | Replace all |
| `:5,10d` | Delete lines 5-10 |
| `q{reg}` | Record macro |
| `@{reg}` | Play macro |
| `@@` | Repeat last macro |

### Visual Mode

| Command | Description |
|---------|-------------|
| `v` | Visual character mode |
| `V` | Visual line mode |
| `Ctrl+v` | Visual block mode |
| `>` | Indent selection |
| `<` | Unindent selection |
| `=` | Auto-indent selection |

---

## Sandbox Mode

Practice freely with custom text or built-in samples.

### Features

- **Import custom files** - Load your own code to practice
- **Code samples** - Built-in snippets in various languages
- **Vim environment** - Practice motions on real code
- **Statistics tracking** - Monitor your progress

### Using Sandbox Mode

1. Select **Sandbox Mode** from main menu
2. Choose:
   - **Load File** - Import your own text/code
   - **Built-in Samples** - Use provided exercises
   - **Previous Session** - Continue where you left off

3. Practice QWERTY typing while using Vim commands
4. Track your WPM and accuracy

### Sandbox Tips

- Start with simple files, progress to complex code
- Practice the Vim motions you just learned
- Use the Vim cheat sheet (**?** key) for reference
- Save interesting sessions for later practice

---

## Statistics & Progress

View detailed statistics about your learning journey.

### Statistics Dashboard

```
┌─────────────────────────────────────────────────────────────┐
│  Your Progress                                                │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Overall Stats                                              │
│  ───────────────                                            │
│  Total Time:     5h 23m                                     │
│  Sessions:       24                                         │
│  Avg WPM:        42                                         │
│  Best WPM:       68                                         │
│  Avg Accuracy:   94.5%                                      │
│  Current Streak: 7 days                                     │
│                                                             │
│  Lessons Completed                                          │
│  ───────────────────                                        │
│  QWERTY: 7/10  ███████░░░                                  │
│  Vim:     8/20  ████████░░░░░░░░░░░░                       │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

### Error Heatmap

Visual representation of your most problematic keys:

```
    ┌─────────────────────────────────────────────────────────────┐
    │                                                             │
    │      1  2  3  4  5  6  7  8  9  0                          │
    │         W  E        Y  U                                    │
    │      A  S  D  F        J  K  L                              │
    │         X        V  B  N  M                                 │
    │                                                             │
    │  Legend: ░ Rare  ▓ Often  █ Very Often                      │
    │                                                             │
    └─────────────────────────────────────────────────────────────┘
```

### Progress Tracking

- **Daily streak** - Consecutive days of practice
- **Lesson progress** - Visual progress bars
- **WPM history** - Graph of typing speed over time
- **Accuracy trends** - Track improvement

---

## Configuration

Customize the application to your preferences.

### Configuration File Location

- **Linux**: `~/.config/quibord-rs/config.toml`
- **macOS**: `~/Library/Application Support/quibord-rs/config.toml`
- **Windows**: `%APPDATA%\quibord-rs\config.toml`

### Configuration Options

```toml
[display]
theme = "dracula"              # Color theme
show_keyboard = true           # Show keyboard overlay
keyboard_style = "compact"     # "compact" or "full"
show_heatmap = true            # Show error heatmap
animations = true              # Enable animations

[behavior]
# QWERTY mode settings
qwerty.target_wpm = 60.0       # Target WPM for completion
qwerty.min_accuracy = 95.0     # Minimum accuracy %
qwerty.show_real_time_wpm = true

# Vim mode settings
vim.show_cheatsheet = true     # Show Vim command reference
vim.highlight_matches = true   # Highlight search matches

# Stats
stats.save_session_history = true
stats.max_session_history = 100

[keybindings]
quit = "q"
help = "?"
menu = "Esc"
toggle_keyboard = "Tab"
next_lesson = "n"
prev_lesson = "p"
```

### Available Themes

- `default` - Classic terminal colors
- `dracula` - Popular dark theme (purple/cyan accents)
- `gruvbox` - Retro groove theme (warm colors)
- `nord` - Arctic-inspired theme (blue/cyan)
- `monokai` - Vibrant syntax highlighting theme
- `solarized_dark` - Solarized dark variant
- `solarized_light` - Solarized light variant

### Changing Configuration In-App

1. Select **Configuration** from the main menu
2. Navigate with arrow keys
3. Press **Enter** to toggle/change values
4. Changes are saved automatically

---

## Tips for Success

### QWERTY Transition Strategy

**Week 1-2: Foundation**
- Focus ONLY on QWERTY lessons
- Don't use Vim yet
- Master home row positioning
- Practice 15-20 minutes daily

**Week 3-4: Integration**
- Continue QWERTY practice
- Start basic Vim lessons (navigation)
- Use hjkl instead of arrow keys everywhere
- Begin combining both skills

**Week 5+: Proficiency**
- Use combined mode regularly
- Practice with real code in Sandbox
- Challenge yourself with faster speeds
- Review problematic keys from statistics

### Daily Practice Routine

1. **Warm-up** (5 min) - Review previous lesson
2. **New material** (10 min) - Current lesson focus
3. **Cool-down** (5 min) - Sandbox free practice

### Maintaining Your Streak

- Set a daily reminder
- Even 5 minutes counts!
- Practice at the same time each day
- Use streak as motivation

### Accuracy Before Speed

- Aim for 95%+ accuracy
- Speed will come naturally
- Bad habits are hard to unlearn
- It's okay to slow down for accuracy

---

## Troubleshooting

### Terminal Display Issues

**Problem**: UI looks broken or misaligned

**Solutions**:
- Ensure terminal supports Unicode characters
- Check terminal size (minimum 80 columns x 24 rows)
- Try a different terminal emulator:
  - **Linux**: Alacritty, GNOME Terminal, Konsole
  - **macOS**: iTerm2, Terminal.app
  - **Windows**: Windows Terminal, Alacritty

### Keyboard Input Not Working

**Problem**: Keys not registering or behaving strangely

**Solutions**:
- Ensure terminal has focus
- Disable terminal shortcuts that intercept keys:
  - iTerm2: Disable "Option key sends +Esc" if problematic
  - Terminal emulators: Check key binding conflicts
- Some terminal multiplexers (tmux, screen) may interfere

### Performance Issues

**Problem**: Application feels slow or laggy

**Solutions**:
- Disable animations in configuration
- Reduce terminal window size
- Check for conflicting terminal plugins
- Ensure Rust is compiled in release mode for production use

### Statistics Not Saving

**Problem**: Progress is lost between sessions

**Solutions**:
- Check write permissions in config directory
- Ensure disk has free space
- Try manually creating the config directory

### Application Won't Start

**Problem**: Crash on startup or won't launch

**Solutions**:
- Check Rust version: `rustc --version` (need 1.70+)
- Try debug build for error messages: `cargo run`
- Check terminal supports raw mode
- Verify config file syntax if manually edited

---

## FAQ

**Q: Can I use this with AZERTY layout still active?**

A: Yes, but for best results, switch your system to QWERTY before starting. The application reads raw key input, so it works regardless, but practicing with QWERTY layout will build muscle memory faster.

**Q: How long until I'm proficient?**

A: Most users see significant improvement in 2-4 weeks with daily practice:
- Week 1: Basic QWERTY familiarity
- Week 2-3: Comfortable typing, starting Vim
- Week 4+: Building speed and Vim proficiency
- Month 2-3: Full proficiency for most users

**Q: Can I add my own lessons?**

A: Yes! Create TOML files in the lessons directory following the existing format:

```toml
id = "custom_lesson_1"
level = 11
title = "My Custom Lesson"
description = "Practice with custom content"

[[exercises]]
id = "ex1"
type = "typing"
text = "Your custom text here"
target_wpm = 50

[[exercises]]
id = "ex2"
type = "vim"
description = "Practice Vim command"
initial_state = "your code"
commands = ["dw", "ciw"]
```

**Q: Will this work with my IDE?**

A: The application is standalone, but the skills transfer directly:
- QWERTY: Works with any editor
- Vim: Enable Vim mode in VS Code, IntelliJ, etc.
- Combined: Use Vim extension with your IDE

**Q: Can I reset my progress?**

A: Yes, delete or rename the statistics file:
- **Linux/macOS**: `~/.local/share/quibord-rs/stats.json`
- **Windows**: `%APPDATA%\quibord-rs\stats.json`

**Q: How do I report a bug?**

A: Open an issue on GitHub with:
- Your operating system
- Terminal emulator name and version
- Rust version (`rustc --version`)
- Steps to reproduce the bug
- Expected vs actual behavior

**Q: Is there a dark mode?**

A: All themes are optimized for dark terminals. Use themes like `dracula`, `nord`, or `gruvbox` for the best dark mode experience.

**Q: Can I use this for other keyboard layouts?**

A: The application is specifically designed for AZERTY → QWERTY transition. However, the Vim training works regardless of your keyboard layout.

**Q: What's the difference between Sandbox and lessons?**

A: 
- **Lessons**: Structured learning with specific objectives and exercises
- **Sandbox**: Free-form practice with your own content or built-in samples

---

## Getting Help

- **In-app help**: Press `?` at any time
- **GitHub Issues**: Report bugs and request features
- **Documentation**: See [README.md](../README.md) for overview

---

**Happy typing and Vim-ing!** 🚀


### Available Themes

- `default` - Classic terminal colors
- `dracula` - Popular dark theme (purple/cyan accents)
- `gruvbox` - Retro groove theme (warm colors)
- `nord` - Arctic-inspired theme (blue/cyan)
- `monokai` - Vibrant syntax highlighting theme
- `solarized_dark` - Solarized dark variant
- `solarized_light` - Solarized light variant

### Changing Configuration In-App

1. Select **Configuration** from the main menu
2. Navigate with arrow keys
3. Press **Enter** to toggle/change values
4. Changes are saved automatically

---

## Tips for Success

### QWERTY Transition Strategy

**Week 1-2: Foundation**
- Focus ONLY on QWERTY lessons
- Don't use Vim yet
- Master home row positioning
- Practice 15-20 minutes daily

**Week 3-4: Integration**
- Continue QWERTY practice
- Start basic Vim lessons (navigation)
- Use hjkl instead of arrow keys everywhere
- Begin combining both skills

**Week 5+: Proficiency**
- Use combined mode regularly
- Practice with real code in Sandbox
- Challenge yourself with faster speeds
- Review problematic keys from statistics

### Daily Practice Routine

1. **Warm-up** (5 min) - Review previous lesson
2. **New material** (10 min) - Current lesson focus
3. **Cool-down** (5 min) - Sandbox free practice

### Maintaining Your Streak

- Set a daily reminder
- Even 5 minutes counts!
- Practice at the same time each day
- Use streak as motivation

### Accuracy Before Speed

- Aim for 95%+ accuracy
- Speed will come naturally
- Bad habits are hard to unlearn
- It's okay to slow down for accuracy

---

## Troubleshooting

### Terminal Display Issues

**Problem**: UI looks broken or misaligned

**Solutions**:
- Ensure terminal supports Unicode characters
- Check terminal size (minimum 80 columns x 24 rows)
- Try a different terminal emulator:
  - **Linux**: Alacritty, GNOME Terminal, Konsole
  - **macOS**: iTerm2, Terminal.app
  - **Windows**: Windows Terminal, Alacritty

### Keyboard Input Not Working

**Problem**: Keys not registering or behaving strangely

**Solutions**:
- Ensure terminal has focus
- Disable terminal shortcuts that intercept keys:
  - iTerm2: Disable "Option key sends +Esc" if problematic
  - Terminal emulators: Check key binding conflicts
- Some terminal multiplexers (tmux, screen) may interfere

### Performance Issues

**Problem**: Application feels slow or laggy

**Solutions**:
- Disable animations in configuration
- Reduce terminal window size
- Check for conflicting terminal plugins
- Ensure Rust is compiled in release mode for production use

### Statistics Not Saving

**Problem**: Progress is lost between sessions

**Solutions**:
- Check write permissions in config directory
- Ensure disk has free space
- Try manually creating the config directory

### Application Won't Start

**Problem**: Crash on startup or won't launch

**Solutions**:
- Check Rust version: `rustc --version` (need 1.70+)
- Try debug build for error messages: `cargo run`
- Check terminal supports raw mode
- Verify config file syntax if manually edited

---

## FAQ

**Q: Can I use this with AZERTY layout still active?**

A: Yes, but for best results, switch your system to QWERTY before starting. The application reads raw key input, so it works regardless, but practicing with QWERTY layout will build muscle memory faster.

**Q: How long until I'm proficient?**

A: Most users see significant improvement in 2-4 weeks with daily practice:
- Week 1: Basic QWERTY familiarity
- Week 2-3: Comfortable typing, starting Vim
- Week 4+: Building speed and Vim proficiency
- Month 2-3: Full proficiency for most users

**Q: Can I add my own lessons?**

A: Yes! Create TOML files in the lessons directory following the existing format:

```toml
id = "custom_lesson_1"
level = 11
title = "My Custom Lesson"
description = "Practice with custom content"

[[exercises]]
id = "ex1"
type = "typing"
text = "Your custom text here"
target_wpm = 50

[[exercises]]
id = "ex2"
type = "vim"
description = "Practice Vim command"
initial_state = "your code"
commands = ["dw", "ciw"]
```

**Q: Will this work with my IDE?**

A: The application is standalone, but the skills transfer directly:
- QWERTY: Works with any editor
- Vim: Enable Vim mode in VS Code, IntelliJ, etc.
- Combined: Use Vim extension with your IDE

**Q: Can I reset my progress?**

A: Yes, delete or rename the statistics file:
- **Linux/macOS**: `~/.local/share/azerty-trainer/stats.json`
- **Windows**: `%APPDATA%\azerty-trainer\stats.json`

**Q: How do I report a bug?**

A: Open an issue on GitHub with:
- Your operating system
- Terminal emulator name and version
- Rust version (`rustc --version`)
- Steps to reproduce the bug
- Expected vs actual behavior

**Q: Is there a dark mode?**

A: All themes are optimized for dark terminals. Use themes like `dracula`, `nord`, or `gruvbox` for the best dark mode experience.

**Q: Can I use this for other keyboard layouts?**

A: The application is specifically designed for AZERTY → QWERTY transition. However, the Vim training works regardless of your keyboard layout.

**Q: What's the difference between Sandbox and lessons?**

A: 
- **Lessons**: Structured learning with specific objectives and exercises
- **Sandbox**: Free-form practice with your own content or built-in samples

---

## Getting Help

- **In-app help**: Press `?` at any time
- **GitHub Issues**: Report bugs and request features
- **Documentation**: See [README.md](../README.md) for overview

---

**Happy typing and Vim-ing!** 🚀
