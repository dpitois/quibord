# AZERTY → QWERTY + Vim Trainer

**Type:** Terminal User Interface (TUI) Application  
**Language:** Rust  
**Framework:** Ratatui + Crossterm  
**Purpose:** Transition assistance from AZERTY to QWERTY keyboard layout + Introduction to Vim motions

---

## 1. Project Overview

### 1.1 Objectives
- Assist memorization of QWERTY keyboard layout
- Train dexterity and typing speed
- Monitor progress over time
- Prevent reverting to AZERTY under stress
- Introduce Vim motions progressively
- Prepare for Neovim migration from VS Code/Visual Studio

### 1.2 Target Users
- French developers transitioning from AZERTY to QWERTY
- VS Code/Visual Studio users wanting to learn Vim
- Developers planning to adopt Neovim

### 1.3 Key Features
- Visual QWERTY keyboard display with real-time feedback
- Structured lessons (30 levels: 10 QWERTY + 20 Vim)
- Multiple training modes (words, code, Vim motions, combined)
- Statistics tracking (WPM, accuracy, problematic keys)
- Vim cheat sheet integration
- Sandbox mode for free practice
- Offline PWA-like experience

---

## 2. Technical Stack

### 2.1 Core Technologies
```
Language:     Rust (Edition 2021)
TUI Framework: Ratatui (v0.24+)
Terminal:     Crossterm (v0.27+)
Config:       TOML
Data:         JSON/TOML for lessons
Storage:      Local file system (JSON)
```

### 2.2 Dependencies
```toml
[dependencies]
ratatui = "0.24"
crossterm = "0.27"
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
chrono = "0.4"
anyhow = "1.0"
directories = "5.0"  # For cross-platform config dirs
```

### 2.3 Project Structure
```
azerty-to-qwerty-tui/
├── Cargo.toml
├── config/
│   └── default.toml          # Default configuration
├── data/
│   ├── lessons/
│   │   ├── qwerty/           # QWERTY exercises (levels 1-10)
│   │   │   ├── level_01.toml
│   │   │   └── ...
│   │   └── vim/              # Vim exercises (levels 11-30)
│   │       ├── level_11.toml
│   │       └── ...
│   └── stats/                # User progress (auto-generated)
│       └── progress.json
├── src/
│   ├── main.rs               # Entry point
│   ├── app.rs                # Global application state
│   ├── config.rs             # Configuration management
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── layout.rs         # Screen layouts
│   │   ├── widgets/
│   │   │   ├── keyboard.rs   # Visual keyboard widget
│   │   │   ├── text_area.rs  # Editable text area
│   │   │   ├── stats.rs      # Statistics display
│   │   │   ├── progress_bar.rs
│   │   │   ├── vim_cheatsheet.rs
│   │   │   └── help_popup.rs
│   │   └── themes.rs         # Color themes
│   ├── modes/
│   │   ├── mod.rs
│   │   ├── dashboard.rs      # Main menu
│   │   ├── qwerty_lessons.rs # QWERTY training
│   │   ├── vim_intro.rs      # Vim basics
│   │   ├── vim_motions.rs    # Navigation commands
│   │   ├── vim_text_objects.rs
│   │   ├── vim_editing.rs    # Insert/change/delete
│   │   ├── vim_combined.rs   # QWERTY + Vim together
│   │   ├── free_practice.rs  # Sandbox mode
│   │   └── stats_view.rs     # Progress statistics
│   ├── models/
│   │   ├── mod.rs
│   │   ├── lesson.rs         # Lesson data structures
│   │   ├── stats.rs          # Statistics models
│   │   └── input.rs          # Input handling
│   ├── input.rs              # Keyboard event handling
│   ├── stats_collector.rs    # Progress tracking
│   └── utils.rs              # Helper functions
└── README.md
```

---

## 3. Data Models

### 3.1 Lesson Structure
```rust
// src/models/lesson.rs

pub struct Lesson {
    pub id: String,
    pub level: u32,
    pub category: LessonCategory,
    pub title: String,
    pub description: String,
    pub exercises: Vec<Exercise>,
    pub target_wpm: u32,
    pub target_accuracy: f32,
    pub focus_keys: Vec<char>,        // Keys to master
    pub vim_commands: Vec<String>,    // Vim commands introduced
    pub hints: Vec<String>,
    pub estimated_duration_minutes: u32,
}

pub enum LessonCategory {
    QwertyLetters,       // Levels 1-3
    QwertySymbols,       // Level 4
    QwertyProblematic,   // Level 5 (A/Q, Z/W, M)
    QwertyWords,         // Levels 6-9
    QwertyCode,          // Level 10
    VimNavigation,       // Levels 11-15 (hjkl, w, b, etc.)
    VimEditing,          // Levels 16-20 (i, a, d, c, etc.)
    VimTextObjects,      // Levels 21-25 (iw, i", i{)
    VimAdvanced,         // Levels 26-30
    Combined,            // Mixed QWERTY + Vim
}

pub struct Exercise {
    pub id: String,
    pub content: String,              // Text to type
    pub display_mode: DisplayMode,
    pub vim_target: Option<VimTarget>, // For Vim lessons
    pub hint: Option<String>,
}

pub enum DisplayMode {
    TypeToCopy,        // Classic typing
    VimNavigation,     // Navigate to target
    VimCommand,        // Execute specific command
    RefactorChallenge, // Complete refactoring task
}

pub struct VimTarget {
    pub start_position: (u32, u32),   // Line, Column
    pub target_position: (u32, u32),
    pub required_command: String,
}
```

### 3.2 Statistics Model
```rust
// src/models/stats.rs

pub struct UserProgress {
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub last_session: DateTime<Utc>,
    pub current_level: CurrentLevel,
    pub sessions: Vec<Session>,
    pub global_stats: GlobalStats,
    pub streak_days: u32,
}

pub struct CurrentLevel {
    pub qwerty_level: u32,        // 1-10
    pub vim_level: u32,           // 11-30
    pub vim_intro_complete: bool,
}

pub struct Session {
    pub date: DateTime<Utc>,
    pub duration_seconds: u32,
    pub lesson_id: String,
    pub exercises_completed: u32,
    pub wpm_avg: f32,
    pub accuracy_avg: f32,
    pub errors: Vec<KeyError>,
    pub vim_commands_used: Vec<VimCommandStat>,
}

pub struct KeyError {
    pub expected: char,
    pub pressed: char,
    pub timestamp: DateTime<Utc>,
    pub context: String,          // Surrounding text
}

pub struct VimCommandStat {
    pub command: String,
    pub count: u32,
    pub correct_context: bool,    // Was it used appropriately?
}

pub struct GlobalStats {
    pub total_sessions: u32,
    pub total_time_minutes: u32,
    pub qwerty_wpm_best: f32,
    pub qwerty_wpm_current: f32,
    pub accuracy_best: f32,
    pub accuracy_current: f32,
    pub problematic_keys: Vec<(char, u32)>, // Key, error count
    pub vim_commands_mastered: Vec<String>,
    pub vim_efficiency_score: f32, // 0-100
}
```

### 3.3 Configuration Model
```rust
// src/config.rs

#[derive(Debug, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub qwerty: QwertyConfig,
    pub vim: VimConfig,
    pub progression: ProgressionConfig,
}

#[derive(Debug, Deserialize)]
pub struct GeneralConfig {
    pub theme: String,              // "dracula", "gruvbox", "nord", "solarized"
    pub show_keyboard: bool,
    pub sound_enabled: bool,
    pub auto_advance: bool,
    pub language: String,           // "fr", "en"
}

#[derive(Debug, Deserialize)]
pub struct QwertyConfig {
    pub target_wpm: u32,
    pub min_accuracy: f32,          // 0.0 - 100.0
    pub lesson_timeout_seconds: u32,
    pub show_azerty_overlay: bool,  // Show AZERTY comparison
}

#[derive(Debug, Deserialize)]
pub struct VimConfig {
    pub show_cheatsheet: bool,
    pub strict_mode: bool,          // true = must use Vim keys
    pub start_in_normal_mode: bool,
    pub cheat_sheet_layout: CheatSheetLayout,
}

#[derive(Debug, Deserialize)]
pub struct ProgressionConfig {
    pub daily_goal_minutes: u32,
    pub reminder_enabled: bool,
    pub auto_unlock_lessons: bool,
}

pub enum CheatSheetLayout {
    Hidden,
    Compact,    // Bottom line
    Expanded,   // Side panel
}
```

---

## 4. UI Screens & Layouts

### 4.1 Dashboard (Main Menu)
**Purpose:** Entry point, progress overview, mode selection

**Layout:**
```
┌───────────────────────────────────────────────────────────────┐
│ Header: AZERTY→QWERTY + Vim Trainer    [?] Help  [q] Quit    │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  Global Progress: [████████████████░░░░░░] 72%               │
│                                                               │
│  ┌────────────────────────┐  ┌──────────────────────────────┐│
│  │ QWERTY Training        │  │ Vim Introduction             ││
│  │                        │  │                              ││
│  │ [1] Letters (ASDF)     │  │ [4] hjkl Navigation          ││
│  │ [2] Symbols & Numbers  │  │ [5] Word Motions (w, b, e)   ││
│  │ [3] Code & Practice    │  │ [6] Text Objects             ││
│  │                        │  │                              ││
│  │ Current: Level 3/10    │  │ Current: Lesson 2/20         ││
│  │ Progress: [████░░░░░░] │  │ Progress: [██░░░░░░░░]       ││
│  │                        │  │                              ││
│  │ [Enter] Continue       │  │ [Enter] Start                ││
│  └────────────────────────┘  └──────────────────────────────┘│
│                                                               │
│  ┌────────────────────────┐  ┌──────────────────────────────┐│
│  │ Combined Training      │  │ Free Practice                ││
│  │                        │  │                              ││
│  │ Mix QWERTY + Vim       │  │ Open sandbox mode            ││
│  │ challenges             │  │ Import your own files        ││
│  │                        │  │                              ││
│  │ [c] Start Challenge    │  │ [f] Open Editor              ││
│  └────────────────────────┘  └──────────────────────────────┘│
│                                                               │
│  [s] Statistics  [C] Configuration  [a] About                │
└───────────────────────────────────────────────────────────────┘
```

**Key Bindings:**
- `1-6` : Quick select mode
- `Enter` : Continue current lesson
- `s` : Statistics view
- `C` : Configuration
- `q` / `Esc` : Quit
- `?` : Help popup

---

### 4.2 QWERTY Lesson Screen
**Purpose:** Classic typing practice with visual keyboard

**Layout:**
```
┌───────────────────────────────────────────────────────────────┐
│ Level 3: Symbols (Code)          Time: 02:34   Errors: 3/50  │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  Target Text:                                                 │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │ function calculateSum(a, b) { return a + b; }           │ │
│  │ function calculateSum(a, b) { return a + b; }           │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  Your Input:                                                  │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │ function calculateSum(a, b) { return a + b; }           │ │
│  │ function calculateSum(a, b) { return a + b; }           │ │
│  │ function calculateSum(a, b) { return a + ┃              │ │
│  └─────────────────────────────────────────────────────────┘ │
│  Progress: [████████████████████░░░░░░░░░░] 60%              │
│                                                               │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │                    QWERTY KEYBOARD                      │ │
│  │                                                         │ │
│  │  ┌───┬───┬───┬───┬───┬───┬───┬───┬───┬───┬───┬───┐     │ │
│  │  │ ` │ 1 │ 2 │ 3 │ 4 │ 5 │ 6 │ 7 │ 8 │ 9 │ 0 │ - │     │ │
│  │  ├───┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴───┤ │ │
│  │  │ Tab │ Q │ W │ E │ R │ T │ Y │ U │ I │ O │ P │ [ │ │ │
│  │  ├─────┴┬──┴┬──┴┬──┴┬──┴┬──┴┬──┴┬──┴┬──┴┬──┴┬──┴─────┤ │ │
│  │  │ Caps │ A │ S │ D │ F │ G │ H │ J │ K │ L │ ; │ ' │  │ │
│  │  ├──────┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬─┴─┬──────┤ │ │
│  │  │ Shift  │ Z │ X │ C │ V │ B │ N │ M │ , │ . │ / │  │ │
│  │  └────────┴───┴───┴───┴───┴───┴───┴───┴───┴───┴──────┘ │ │
│  │                                                         │ │
│  │  ↑ Next: 'b' (highlighted)                              │ │
│  │  Last error: 'k' instead of 'b'                         │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  WPM: 42 | Accuracy: 94% | Streak: 12                        │
│                                                               │
│  [Esc] Menu  [Tab] Toggle AZERTY overlay  [Ctrl+R] Restart   │
└───────────────────────────────────────────────────────────────┘
```

**Key Bindings:**
- Any character : Type
- `Backspace` : Delete last character
- `Esc` : Pause menu
- `Tab` : Toggle AZERTY overlay
- `Ctrl+R` : Restart lesson
- `Ctrl+S` : Skip exercise (penalty)

**Visual Feedback:**
- Correct char: Green
- Wrong char: Red + error sound (if enabled)
- Current position: Cursor
- Keyboard: Next key highlighted, errors shown

---

### 4.3 Vim Navigation Lesson
**Purpose:** Learn hjkl and basic motions

**Layout:**
```
┌───────────────────────────────────────────────────────────────┐
│ Vim Lesson 1: hjkl Navigation        Progress: 45%           │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  Objective: Navigate the cursor to the target 'X'           │
│                                                               │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │  # Navigating with Vim                                  │ │
│  │                                                         │ │
│  │  @ Start here                                           │ │
│  │  .                                                      │ │
│  │  .                                                      │ │
│  │  .                                                      │ │
│  │  X Target                                               │ │
│  │                                                         │ │
│  │  Hint: Use h(←) j(↓) k(↑) l(→)                         │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  Commands entered: j j j j l                                │
│                                                               │
│  [i] Enter Insert Mode  [:q] Quit Lesson  [?] Help          │
└───────────────────────────────────────────────────────────────┘
```

**Key Bindings:**
- `hjkl` : Navigation
- `i` : Switch to Insert mode (lesson context)
- `Esc` : Back to Normal mode
- `:` : Command line (for :q, :w, etc.)
- `?` : Show help

---

### 4.4 Vim Text Objects Lesson
**Purpose:** Learn iw, a", i{, etc.

**Layout:**
```
┌───────────────────────────────────────────────────────────────┐
│ Vim Lesson 4: Text Objects (iw, a", i{)                    │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  Exercise: Change the word under cursor                      │
│                                                               │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │  function calculateSum(a, b) {                          │ │
│  │    return a + b;                                        │ │
│  │  }                                                      │ │
│  │                                                         │ │
│  │  Cursor position: c̲a̲l̲c̲u̲l̲a̲t̲e̲S̲u̲m̲  (underline)            │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  Task: Type the command to change this word                  │
│  Expected: ciw                                                │
│                                                               │
│  Your input: c i _                                            │
│                                                               │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │ VIM CHEAT SHEET                                         │ │
│  │ ┌──────────────┬──────────────┬──────────────┐         │ │
│  │ │ iw = in word │ a" = around "│ i( = in ()   │         │ │
│  │ │ aw = around w│ i" = in "   │ a( = around ()│        │ │
│  │ │ i{ = in {}   │ it = in tag │ as = around s│         │ │
│  │ └──────────────┴──────────────┴──────────────┘         │ │
│  │ c = change | d = delete | y = yank | v = visual        │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  [Esc] Cancel  [Enter] Execute                              │
└───────────────────────────────────────────────────────────────┘
```

---

### 4.5 Combined Training Mode
**Purpose:** Practice QWERTY typing with Vim commands

**Layout:**
```
┌───────────────────────────────────────────────────────────────┐
│ Combined Challenge: Refactor This Code                       │
│ QWERTY + Vim Efficiency Test                                 │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  Challenge: Replace all 'var' with 'const'                   │
│                                                               │
│  Before:                                                      │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │  1│ var x = 10;                                        │ │
│  │  2│ var y = 20;                                        │ │
│  │  3│ var result = x + y;                                │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  After (Goal):                                                │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │  1│ const x = 10;                                       │ │
│  │  2│ const y = 20;                                       │ │
│  │  3│ const result = x + y;                               │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  Most efficient solution: *cwconst→n.n.                      │
│  Your solution efficiency: 85%                               │
│                                                               │
│  Mode: NORMAL  |  Command: _                                 │
│                                                               │
│  [i] Insert  [v] Visual  [V] Line Visual  [:] Command       │
└───────────────────────────────────────────────────────────────┘
```

---

### 4.6 Free Practice (Sandbox)
**Purpose:** Open editor with Vim bindings

**Layout:**
```
┌───────────────────────────────────────────────────────────────┐
│ Free Practice Mode                       untitled.txt [+][]  │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │  Paste or type your own code here...                   │ │
│  │                                                         │ │
│  │  function example() {                                   │ │
│  │    console.log("Practice QWERTY + Vim here!");         │ │
│  │    return true;                                         │ │
│  │  }                                                      │ │
│  │                                                         │ │
│  │  ┃                                                      │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  Real-time Stats:                                             │
│  WPM: 38 | Accuracy: 89% | Vim commands: 12                  │
│                                                               │
│  [Ctrl+O] Open file  [Ctrl+S] Save  [:w] Save  [:q] Quit    │
└───────────────────────────────────────────────────────────────┘
```

---

### 4.7 Statistics View
**Purpose:** Show detailed progress

**Layout:**
```
┌───────────────────────────────────────────────────────────────┐
│ Your Progress Statistics                        [Esc] Back   │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  OVERVIEW                                                     │
│  ├── Sessions: 24 | Total time: 8h 32m | Streak: 🔥 5 days   │
│  ├── QWERTY Level: 6/10 | Vim Level: 8/20                    │
│  └── Completion: 42%                                         │
│                                                               │
│  QWERTY PROGRESSION                                           │
│  WPM:    ████░░░░░░ 32 → ████████░░ 48 (+16)                │
│  Acc:    ████████░░ 82% → █████████░ 91% (+9%)              │
│                                                               │
│  PROBLEMATIC KEYS (Heatmap)                                   │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │  'q' ████████ 24 errors  |  'w' ████░░░░ 12 errors    │ │
│  │  ';' ██████░░ 18 errors  |  'm' ██░░░░░░  8 errors    │ │
│  └─────────────────────────────────────────────────────────┘ │
│                                                               │
│  VIM MASTERY                                                  │
│  Commands learned: 23/50                                      │
│  Top used: dw(12×) ci"(8×) vip(5×) gg(4×)                    │
│  Efficiency score: 67/100                                    │
│                                                               │
│  LAST 7 DAYS                                                  │
│  Mon ███ 45m | Tue ██████ 90m | Wed ███ 40m | Thu ██ 25m    │
│  Fri █████ 75m | Sat ████████ 120m | Sun ████ 60m          │
│                                                               │
│  [1] Export data  [2] Reset progress  [3] Weekly report     │
└───────────────────────────────────────────────────────────────┘
```

---

## 5. Lesson Curriculum

### Phase 1: QWERTY Fundamentals (Levels 1-10)

#### Level 1: Home Row (ASDF JKL;)
**Focus:** Position des doigts de base
**Exercises:**
```toml
[[exercises]]
id = "home_row_1"
content = "asdf asdf asdf jkl; jkl; asdf jkl;"
display_mode = "TypeToCopy"

[[exercises]]
id = "home_row_2"
content = "sad fad lad dad; ask flask fall;"
display_mode = "TypeToCopy"
```

#### Level 2: Top Row (QWERTY UIOP)
**Focus:** Index, majeur, annulaire étendus
**Exercises:**
```toml
content = "query type write quiet pretty upset"
content = "quit upper irony pour equip trooper"
```

#### Level 3: Bottom Row (ZXCVBNM)
**Focus:** Annulaire, auriculaire
**Exercises:**
```toml
content = "zoo xray vacuum carbon bamboo movie"
content = "zoom mixed frozen amazing making"
```

#### Level 4: Numbers and Symbols
**Focus:** Chiffres et symboles fréquents en code
**Exercises:**
```toml
content = "123 456 789 0"
content = "!@#$%^&*()_+-=[]{}|;':\",./<>?"
```

#### Level 5: Problematic Keys (AZERTY → QWERTY)
**Focus:** Touches qui changent de position
**Problem keys:** A↔Q, Z↔W, M→;, accents
**Exercises:**
```toml
content = "aqua quality zap wizard amaze"
content = "zoom wave zone wasp quiz"
content = "maison; maison; machine; machine;"
```

#### Level 6-7: French Words
**Focus:** Mots français fréquents
**Exercises:**
```toml
content = "bonjour comment allez vous aujourd'hui"
content = "developpement programme fonction variable"
```

#### Level 8-9: English Technical Terms
**Focus:** Termes de programmation
**Exercises:**
```toml
content = "function return const variable import export"
content = "interface class extends implements async await"
```

#### Level 10: Code Snippets
**Focus:** Syntaxe réelle
**Exercises:**
```toml
content = '''function calculateSum(a, b) {
  return a + b;
}'''

content = '''const user = {
  name: "John",
  age: 30,
  email: "john@example.com"
};'''
```

---

### Phase 2: Vim Introduction (Levels 11-15)

#### Level 11: hjkl Navigation
**Focus:** Déplacer le curseur sans flèches
**Exercises:**
```toml
[[exercises]]
id = "hjkl_basics"
display_mode = "VimNavigation"
content = "Navigate from @ to X"
grid = [
  "# Simple navigation",
  "@.......",
  "........",
  "........X"
]
required_commands = ["j", "j", "l", "l", "l", "l", "l", "l", "l"]

[[exercises]]
id = "hjkl_maze"
display_mode = "VimNavigation"
content = "Navigate through the maze"
grid = [
  "########",
  "@...#..X",
  "###.#.##",
  "#.....##",
  "########"
]
```

#### Level 12: Word Motions (w, b, e, ge)
**Focus:** Se déplacer par mots
**Exercises:**
```toml
[[exercises]]
id = "word_motions"
content = "function calculateSum(a, b) { return a + b; }"
display_mode = "VimNavigation"
task = "Place cursor on 'return' using word motions"
required_commands = ["w", "w", "w"]
```

#### Level 13: Line Navigation (0, ^, $)
**Focus:** Début et fin de ligne
**Exercises:**
```toml
content = "    const result = calculateSum(10, 20);"
task = "Go to start of line (^), then end ($), then first non-blank (^)"
```

#### Level 14: Screen Navigation (H, M, L, Ctrl+D/U)
**Focus:** Se déplacer dans l'écran
**Exercises:**
```toml
content = "Large file with 50 lines..."
task = "Go to top of screen (H), middle (M), bottom (L)"
```

#### Level 15: File Navigation (gg, G, :number)
**Focus:** Début/fin de fichier, lignes spécifiques
**Exercises:**
```toml
task = "Go to line 10 (:10), then top (gg), then bottom (G)"
```

---

### Phase 3: Vim Editing (Levels 16-20)

#### Level 16: Insertion Modes (i, a, o, I, A, O)
**Focus:** Comment entrer en mode insertion
**Exercises:**
```toml
[[exercises]]
id = "insert_modes"
content = "function greet() { }"
task = "Add 'console.log(\"hello\")' inside braces using 'i'"
cursor_start = [1, 16]  # After opening brace

[[exercises]]
id = "insert_advanced"
content = "const name"
task = "Add ' = \"John\"' at end of line using 'A'"
```

#### Level 17: Deletion (x, dd, dw, d$, d0)
**Focus:** Supprimer du texte
**Exercises:**
```toml
content = "delete this unnecessary word here"
task = "Delete 'unnecessary' with dw, then delete line with dd"
```

#### Level 18: Change (r, cw, cc, C)
**Focus:** Remplacer/modifier
**Exercises:**
```toml
content = "var name = 'John';"
task = "Change 'var' to 'const' using cw"
```

#### Level 19: Yank and Paste (yy, p, P)
**Focus:** Copier-coller Vim-style
**Exercises:**
```toml
content = "line 1\nline 2\nline 3"
task = "Copy line 1 (yy) and paste it after line 3 (p)"
```

#### Level 20: Undo/Redo/Repeat (u, Ctrl+R, .)
**Focus:** Annuler et répéter
**Exercises:**
```toml
content = "make some changes here"
task = "Make 3 changes, undo them (u), redo (Ctrl+R), repeat last change (.)"
```

---

### Phase 4: Vim Text Objects (Levels 21-25)

#### Level 21: Words (iw, aw)
**Focus:** Sélectionner des mots
**Exercises:**
```toml
content = "function calculateSum() { }"
task = "Delete word under cursor: diw, then change it: ciw"
```

#### Level 22: Quotes (i", a", i', a')
**Focus:** Texte entre guillemets
**Exercises:**
```toml
content = 'const message = "Hello World";'
task = "Change text inside quotes: ci\", delete with quotes: da\""
```

#### Level 23: Parentheses (i(, a(, i), a))
**Focus:** Contenu parenthèses
**Exercises:**
```toml
content = "calculateSum(a, b, c)"
task = "Change arguments: ci(, delete with parens: da("
```

#### Level 24: Braces (i{, a{, i}, a})
**Focus:** Blocs de code
**Exercises:**
```toml
content = "function test() { return true; }"
task = "Change function body: ci{, delete function: da{"
```

#### Level 25: Tags (it, at) - HTML/XML
**Focus:** Balises HTML
**Exercises:**
```toml
content = "<div class='container'>Content here</div>"
task = "Change tag content: cit, delete with tags: dat"
```

---

### Phase 5: Vim Advanced (Levels 26-30)

#### Level 26: Search (/pattern, n, N, *, #)
**Focus:** Recherche dans le fichier
**Exercises:**
```toml
content = "foo bar foo baz foo"
task = "Search for 'foo' (/foo), next occurrence (n), previous (N)"
```

#### Level 27: Substitution (:s/old/new/g)
**Focus:** Rechercher-remplacer
**Exercises:**
```toml
content = "var x = 1;\nvar y = 2;\nvar z = 3;"
task = "Replace all 'var' with 'const' (: %s/var/const/g)"
```

#### Level 28: Macros (qa...q, @a, @@)
**Focus:** Automatisation
**Exercises:**
```toml
content = "line 1\nline 2\nline 3"
task = "Record macro to add '- ' at start of line, replay on all lines"
```

#### Level 29: Visual Mode (v, V, Ctrl+V)
**Focus:** Sélection visuelle
**Exercises:**
```toml
content = "select this word\nselect this line\nblock\nblock"
task = "Visual mode: v (char), V (line), Ctrl+V (block)"
```

#### Level 30: Final Challenge
**Focus:** Tout combiner
**Exercises:**
```toml
content = "Complex refactoring task with 20 steps"
task = "Complete full refactoring using all Vim knowledge"
```

---

## 6. Error Detection & Analytics

### 6.1 Common AZERTY→QWERTY Confusions
```rust
pub const AZERTY_QWERTY_CONFUSIONS: &[(&str, &str)] = &[
    ("a", "q"),  // Most common
    ("q", "a"),
    ("z", "w"),
    ("w", "z"),
    ("m", ";"),
    (";", "m"),
    (".", "."),  // Same position
    (",", ","),  // Same position
];
```

### 6.2 Error Classification
```rust
pub enum ErrorType {
    AzertyConfusion { expected_qwerty: char, pressed_azerty: char },
    FingerSlip { expected: char, pressed: char, distance: u8 },
    Timing { char: char, time_ms: u32 }, // Too slow
    VimCommandError { expected: String, pressed: String },
}
```

### 6.3 Statistics Calculation
```rust
impl StatsCollector {
    pub fn calculate_wpm(&self, chars_typed: usize, time_seconds: u32) -> f32 {
        let words = chars_typed as f32 / 5.0;
        let minutes = time_seconds as f32 / 60.0;
        words / minutes
    }
    
    pub fn calculate_accuracy(&self, correct: usize, total: usize) -> f32 {
        (correct as f32 / total as f32) * 100.0
    }
    
    pub fn identify_problematic_keys(&self, errors: &[KeyError]) -> Vec<(char, u32)> {
        // Group by key and count
        // Return sorted by error count desc
    }
}
```

---

## 7. Keyboard Visualization Widget

### 7.1 Layout Definition
```rust
pub struct KeyboardWidget {
    pub layout: KeyboardLayout,
    pub highlight_next: Option<char>,
    pub show_azerty_overlay: bool,
    pub pressed_keys: HashMap<char, KeyState>,
}

pub enum KeyboardLayout {
    Qwerty,
    Azerty,
}

pub struct KeyState {
    pub is_pressed: bool,
    pub is_error: bool,
    pub is_next: bool,
}

impl KeyboardWidget {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // Render ASCII art keyboard
        // Highlight next key in green
        // Show errors in red
        // Optional: Show AZERTY equivalent in gray
    }
}
```

### 7.2 Key Positions (for highlighting)
```rust
pub const QWERTY_KEY_POSITIONS: &[(char, (u16, u16))] = &[
    ('`', (0, 0)), ('1', (0, 1)), ('2', (0, 2)), // ... etc
    ('q', (1, 1)), ('w', (1, 2)), ('e', (1, 3)), // ... etc
    ('a', (2, 1)), ('s', (2, 2)), ('d', (2, 3)), // ... etc
    ('z', (3, 1)), ('x', (3, 2)), ('c', (3, 3)), // ... etc
];
```

---

## 8. Configuration File

### 8.1 Default Configuration (config/default.toml)
```toml
[general]
theme = "dracula"
show_keyboard = true
sound_enabled = false
auto_advance = false
language = "fr"

[qwerty]
target_wpm = 60
min_accuracy = 95.0
lesson_timeout_seconds = 300
show_azerty_overlay = true

[vim]
show_cheatsheet = true
strict_mode = false
start_in_normal_mode = true
cheat_sheet_layout = "compact"

[progression]
daily_goal_minutes = 15
reminder_enabled = false
auto_unlock_lessons = true

[keybindings]
quit = "q"
help = "?"
menu = "Esc"
next_lesson = "Enter"
prev_lesson = "Backspace"
toggle_keyboard = "Tab"
restart = "Ctrl+r"
skip = "Ctrl+s"
```

### 8.2 Themes
```rust
pub enum Theme {
    Dracula,
    Gruvbox,
    Nord,
    Solarized,
    Monokai,
}

pub struct ThemeColors {
    pub background: Color,
    pub foreground: Color,
    pub accent: Color,
    pub success: Color,
    pub error: Color,
    pub warning: Color,
    pub muted: Color,
    pub highlight: Color,
}
```

---

## 9. Input Handling

### 9.1 Event Loop
```rust
pub fn run_app(&mut self) -> Result<(), Box<dyn Error>> {
    loop {
        // Draw UI
        self.terminal.draw(|f| self.draw(f))?;
        
        // Handle events
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') if key.modifiers == KeyModifiers::NONE => {
                    if self.should_quit() { break; }
                }
                KeyCode::Esc => self.show_menu(),
                KeyCode::Tab => self.toggle_keyboard(),
                _ => self.handle_input(key),
            }
        }
    }
    Ok(())
}
```

### 9.2 Vim Mode State Machine
```rust
pub enum VimMode {
    Normal,
    Insert,
    Visual,
    VisualLine,
    VisualBlock,
    Command,  // After typing ':'
}

pub struct VimState {
    pub mode: VimMode,
    pub command_buffer: String,
    pub visual_selection: Option<Selection>,
    pub last_command: Option<String>,
    pub registers: HashMap<char, String>,
}
```

---

## 10. Development Roadmap

### Sprint 1: Foundation (Week 1)
- [ ] Initialize Rust project with Cargo
- [ ] Setup Ratatui and Crossterm dependencies
- [ ] Create basic app structure (main.rs, app.rs)
- [ ] Implement terminal initialization and cleanup
- [ ] Basic event loop with quit handler
- [ ] Simple "Hello World" widget

**Deliverable:** Terminal opens, shows welcome screen, quits cleanly

### Sprint 2: Core UI (Week 2)
- [ ] Create layout system (dashboard layout)
- [ ] Implement keyboard widget (static display)
- [ ] Create text area widget
- [ ] Implement basic navigation (menus)
- [ ] Add theme support (at least 1 theme)
- [ ] Help popup system

**Deliverable:** Navigate through screens, see keyboard, toggle help

### Sprint 3: QWERTY Lessons (Week 3)
- [ ] Define lesson data structure
- [ ] Create lesson loader (from TOML files)
- [ ] Implement QWERTY typing mode
- [ ] Add input validation and error detection
- [ ] Calculate WPM and accuracy
- [ ] Progress tracking (save to file)
- [ ] Create 3 sample lessons

**Deliverable:** Complete typing lessons with scoring

### Sprint 4: Statistics (Week 4)
- [ ] Design progress data model
- [ ] Implement stats collector
- [ ] Create statistics view screen
- [ ] Add progress persistence
- [ ] Heatmap visualization
- [ ] Session history

**Deliverable:** See detailed stats after lessons

### Sprint 5: Vim Introduction (Week 5)
- [ ] Implement Vim mode state machine
- [ ] hjkl navigation lessons
- [ ] Visual cursor movement
- [ ] Mode switching (i, Esc)
- [ ] Vim cheat sheet widget
- [ ] Create 3 Vim lessons

**Deliverable:** Learn hjkl, see Vim feedback

### Sprint 6: Vim Advanced (Week 6)
- [ ] Word motions (w, b, e)
- [ ] Text objects (iw, i", i{)
- [ ] Delete/Change commands
- [ ] Visual mode
- [ ] Create 5 more Vim lessons
- [ ] Command buffer (:q, :w)

**Deliverable:** Complete Vim lesson set

### Sprint 7: Combined & Polish (Week 7)
- [ ] Combined training mode
- [ ] Free practice sandbox
- [ ] Import custom files
- [ ] Configuration system
- [ ] Export statistics
- [ ] Multiple themes

**Deliverable:** Full featured application

### Sprint 8: Testing & Release (Week 8)
- [ ] Unit tests for core logic
- [ ] Integration tests
- [ ] Documentation
- [ ] README with install instructions
- [ ] Create release builds
- [ ] User testing

**Deliverable:** Release v1.0

---

## 11. Key Bindings Reference

### Global
| Key | Action |
|-----|--------|
| `q` | Quit (from dashboard) |
| `Esc` | Back / Menu |
| `?` | Toggle help |
| `Tab` | Toggle keyboard overlay |
| `1-6` | Quick select mode |

### QWERTY Lessons
| Key | Action |
|-----|--------|
| `Any char` | Type character |
| `Backspace` | Delete last character |
| `Ctrl+R` | Restart lesson |
| `Ctrl+S` | Skip exercise |

### Vim Lessons
| Key | Action |
|-----|--------|
| `hjkl` | Navigate |
| `i` | Insert mode |
| `Esc` | Normal mode |
| `:` | Command mode |
| `u` | Undo |
| `Ctrl+R` | Redo |

### Free Practice
| Key | Action |
|-----|--------|
| `Ctrl+O` | Open file |
| `Ctrl+S` | Save file |
| `:w` | Save (Vim) |
| `:q` | Quit (Vim) |
| `:q!` | Force quit |

---

## 12. Testing Strategy

### Unit Tests
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_wpm_calculation() {
        let collector = StatsCollector::new();
        let wpm = collector.calculate_wpm(300, 60); // 300 chars in 60 seconds
        assert_eq!(wpm, 60.0); // (300/5) / (60/60) = 60 WPM
    }
    
    #[test]
    fn test_error_detection() {
        let error = KeyError::new('a', 'q'); // Expected 'a', got 'q'
        assert!(error.is_azerty_confusion());
    }
}
```

### Integration Tests
- End-to-end lesson completion
- Configuration loading/saving
- Statistics persistence
- Vim command parsing

---

## 13. Deployment & Distribution

### Build Targets
```bash
# Linux
cargo build --release --target x86_64-unknown-linux-gnu

# macOS
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin  # M1/M2

# Windows
cargo build --release --target x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-msvc
```

### Installation Methods
1. **Cargo Install** (for Rust users)
   ```bash
   cargo install azerty-to-qwerty-tui
   ```

2. **Binary Releases** (GitHub Releases)
   - Pre-built binaries for all platforms
   - No dependencies required

3. **Package Managers**
   - Homebrew (macOS)
   - AUR (Arch Linux)
   - Scoop (Windows)

---

## 14. Future Enhancements

### Version 2.0 Ideas
- [ ] Multiplayer races
- [ ] Import from real code repositories
- [ ] Vim plugin integration
- [ ] Custom lesson creator
- [ ] Speech synthesis for accessibility
- [ ] Mobile version (Termux?)
- [ ] Integration with actual Neovim

---

## 15. Resources

### Documentation
- Ratatui Book: https://ratatui.rs/
- Crossterm Docs: https://docs.rs/crossterm/
- Vim Tutor: Built into Vim (`vimtutor`)

### Inspiration
- `vimtutor` - Vim's built-in tutorial
- `gtypist` - GNU typing tutor
- `typespeed` - Terminal typing game
- `kTouch` - KDE typing tutor

### Similar Projects
- vim-adventures.com (Vim learning game)
- typing.io (Code typing practice)
- keybr.com (Adaptive typing tutor)

---

## Appendix A: Sample Lesson File

```toml
# data/lessons/qwerty/level_05.toml
id = "qwerty_level_05"
level = 5
category = "QwertyProblematic"
title = "AZERTY Problematic Keys"
description = "Practice keys that change position: A↔Q, Z↔W, M→;"
target_wpm = 40
target_accuracy = 90.0
focus_keys = ['a', 'q', 'z', 'w', 'm', ';']
hints = [
    "Remember: A is now to the LEFT of Q!",
    "Z and W are swapped compared to AZERTY",
    "M is now on the bottom row, next to the comma"
]
estimated_duration_minutes = 10

[[exercises]]
id = "prob_aq_1"
content = "aqua quality zap wizard amaze queen query"
display_mode = "TypeToCopy"
hint = "A is now LEFT of Q"

[[exercises]]
id = "prob_zw_1"
content = "zoom wave zone wasp wizard zombie zealous"
display_mode = "TypeToCopy"
hint = "Z and W are swapped"

[[exercises]]
id = "prob_m_1"
content = "machine; machine; maison; maison; moment; moment;"
display_mode = "TypeToCopy"
hint = "M is now near the comma, semicolon is where M was"

[[exercises]]
id = "prob_code_1"
content = '''const query = { name: "John", age: 30 };'''
display_mode = "TypeToCopy"
hint = "Watch out for Q and semicolon!"
```

---

**Last Updated:** 2026-02-10  
**Version:** 1.0  
**Status:** Specification Complete - Ready for Implementation
