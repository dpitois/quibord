# Itération 0008: Vim Navigation (hjkl)

## 📋 Objectifs

Implémenter les premières leçons Vim : navigation avec hjkl et mouvements de base.
- Mode Normal vs Insert
- Navigation de base (hjkl)
- Motions de mots (w, b, e)
- Déplacement dans le fichier (gg, G)

## 🎯 Livrable

Un mode Vim introductif où l'utilisateur peut :
- Apprendre hjkl avec exercices visuels
- Naviguer dans un texte avec les commandes Vim
- Voir un cheat sheet intégré
- Passer d'un mode à l'autre (Normal/Insert)
- Compléter des exercices de navigation

## ✅ Tâches Techniques

### 1. Créer l'état Vim
```rust
// src/models/vim_state.rs

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VimMode {
    Normal,
    Insert,
    Visual,
    Command,
}

pub struct VimState {
    pub mode: VimMode,
    pub cursor_position: (usize, usize), // line, column
    pub command_buffer: String,
    pub last_command: Option<String>,
    pub visual_start: Option<(usize, usize)>,
}

impl VimState {
    pub fn new() -> Self {
        Self {
            mode: VimMode::Normal,
            cursor_position: (0, 0),
            command_buffer: String::new(),
            last_command: None,
            visual_start: None,
        }
    }
    
    pub fn enter_normal_mode(&mut self) {
        self.mode = VimMode::Normal;
    }
    
    pub fn enter_insert_mode(&mut self) {
        self.mode = VimMode::Insert;
    }
    
    pub fn enter_visual_mode(&mut self) {
        self.mode = VimMode::Visual;
        self.visual_start = Some(self.cursor_position);
    }
    
    pub fn move_cursor(&mut self, delta_line: isize, delta_col: isize, max_lines: usize, line_len: usize) {
        let (mut line, mut col) = self.cursor_position;
        
        // Appliquer le delta
        if delta_line < 0 {
            line = line.saturating_sub(delta_line.abs() as usize);
        } else {
            line = (line + delta_line as usize).min(max_lines.saturating_sub(1));
        }
        
        if delta_col < 0 {
            col = col.saturating_sub(delta_col.abs() as usize);
        } else {
            col = (col + delta_col as usize).min(line_len.saturating_sub(1));
        }
        
        self.cursor_position = (line, col);
    }
    
    pub fn handle_normal_command(&mut self, c: char, content: &mut Vec<String>) {
        match c {
            'h' => self.move_cursor(0, -1, content.len(), content[self.cursor_position.0].len()),
            'j' => {
                let max_lines = content.len();
                let next_line_len = if self.cursor_position.0 + 1 < content.len() {
                    content[self.cursor_position.0 + 1].len()
                } else {
                    0
                };
                self.move_cursor(1, 0, max_lines, next_line_len);
            }
            'k' => {
                let prev_line_len = if self.cursor_position.0 > 0 {
                    content[self.cursor_position.0 - 1].len()
                } else {
                    0
                };
                self.move_cursor(-1, 0, content.len(), prev_line_len);
            }
            'l' => self.move_cursor(0, 1, content.len(), content[self.cursor_position.0].len()),
            'i' => self.enter_insert_mode(),
            'a' => {
                self.move_cursor(0, 1, content.len(), content[self.cursor_position.0].len());
                self.enter_insert_mode();
            }
            'w' => self.move_to_next_word(content),
            'b' => self.move_to_prev_word(content),
            'e' => self.move_to_end_of_word(content),
            '0' => self.cursor_position.1 = 0,
            '$' => self.cursor_position.1 = content[self.cursor_position.0].len().saturating_sub(1),
            'g' => self.command_buffer.push('g'), // Wait for second 'g'
            'G' => self.cursor_position.0 = content.len().saturating_sub(1),
            ':' => self.mode = VimMode::Command,
            'v' => self.enter_visual_mode(),
            _ => {}
        }
    }
    
    fn move_to_next_word(&mut self, content: &[String]) {
        // Simplifié: avancer d'un mot
        let line = &content[self.cursor_position.0];
        let col = self.cursor_position.1;
        
        if let Some(pos) = line[col..].find(' ') {
            self.cursor_position.1 = col + pos + 1;
        }
    }
    
    fn move_to_prev_word(&mut self, content: &[String]) {
        // Simplifié: reculer d'un mot
        let line = &content[self.cursor_position.0];
        let col = self.cursor_position.1;
        
        if col > 0 {
            if let Some(pos) = line[..col].rfind(' ') {
                self.cursor_position.1 = pos + 1;
            } else {
                self.cursor_position.1 = 0;
            }
        }
    }
    
    fn move_to_end_of_word(&mut self, content: &[String]) {
        // Simplifié: fin du mot courant
        let line = &content[self.cursor_position.0];
        let col = self.cursor_position.1;
        
        if let Some(pos) = line[col..].find(' ') {
            self.cursor_position.1 = col + pos.saturating_sub(1);
        } else {
            self.cursor_position.1 = line.len().saturating_sub(1);
        }
    }
}
```

### 2. Créer le mode Vim Lesson
```rust
// src/modes/vim_lesson_mode.rs

pub struct VimLessonMode {
    lesson: Lesson,
    current_exercise_idx: usize,
    vim_state: VimState,
    content: Vec<String>,
    target_position: Option<(usize, usize)>,
    completed: bool,
    start_time: Option<Instant>,
    commands_used: Vec<String>,
}

impl VimLessonMode {
    pub fn new(lesson: Lesson) -> Self {
        let content = Self::parse_content(&lesson.exercises[0].content);
        let target = Self::parse_target(&lesson.exercises[0]);
        
        Self {
            lesson,
            current_exercise_idx: 0,
            vim_state: VimState::new(),
            content,
            target_position: target,
            completed: false,
            start_time: None,
            commands_used: Vec::new(),
        }
    }
    
    fn parse_content(content: &str) -> Vec<String> {
        content.lines().map(|s| s.to_string()).collect()
    }
    
    fn parse_target(exercise: &Exercise) -> Option<(usize, usize)> {
        // Parser les métadonnées de l'exercice pour trouver la cible
        exercise.target_line_col
    }
    
    pub fn handle_input(&mut self, c: char) {
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }
        
        match self.vim_state.mode {
            VimMode::Normal => {
                let cmd = c.to_string();
                self.vim_state.handle_normal_command(c, &mut self.content);
                self.commands_used.push(cmd);
                self.check_completion();
            }
            VimMode::Insert => {
                if c == 27 as char { // Escape
                    self.vim_state.enter_normal_mode();
                } else {
                    self.insert_char(c);
                }
            }
            VimMode::Command => {
                if c == 27 as char { // Escape
                    self.vim_state.enter_normal_mode();
                    self.vim_state.command_buffer.clear();
                } else if c == '\n' || c == '\r' {
                    self.execute_command();
                } else {
                    self.vim_state.command_buffer.push(c);
                }
            }
            _ => {}
        }
    }
    
    fn insert_char(&mut self, c: char) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            if col <= line_content.len() {
                line_content.insert(col, c);
                self.vim_state.cursor_position.1 += 1;
            }
        }
    }
    
    fn execute_command(&mut self) {
        let cmd = &self.vim_state.command_buffer;
        match cmd.as_str() {
            "q" | "quit" => {
                // Retourner au menu (géré par l'appelant)
            }
            "w" | "write" => {
                // Sauvegarder (pas implémenté pour les leçons)
            }
            line if line.starts_with(|c: char| c.is_ascii_digit()) => {
                // :10 -> aller à la ligne 10
                if let Ok(num) = line.parse::<usize>() {
                    self.vim_state.cursor_position.0 = num.saturating_sub(1).min(self.content.len() - 1);
                }
            }
            _ => {}
        }
        self.vim_state.enter_normal_mode();
        self.vim_state.command_buffer.clear();
    }
    
    fn check_completion(&mut self) {
        if let Some(target) = self.target_position {
            if self.vim_state.cursor_position == target {
                self.completed = true;
            }
        }
    }
}
```

### 3. Créer le widget de contenu Vim
```rust
// src/ui/widgets/vim_content.rs

pub struct VimContentWidget<'a> {
    content: &'a [String],
    cursor: (usize, usize),
    mode: VimMode,
    target: Option<(usize, usize)>,
}

impl<'a> Widget for VimContentWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for (line_idx, line) in self.content.iter().enumerate() {
            let y = area.y + line_idx as u16;
            if y >= area.bottom() {
                break;
            }
            
            // Numéro de ligne
            let line_num = format!("{:3} ", line_idx + 1);
            buf.set_string(area.x, y, &line_num, Style::default().fg(Color::DarkGray));
            
            let x_offset = area.x + 4;
            let available_width = area.width.saturating_sub(4);
            
            // Rendre le contenu de la ligne
            for (col_idx, ch) in line.chars().enumerate() {
                let x = x_offset + col_idx as u16;
                if x >= area.right() || x < x_offset {
                    continue;
                }
                
                let style = if (line_idx, col_idx) == self.cursor {
                    // Curseur
                    match self.mode {
                        VimMode::Normal => Style::default().bg(Color::White).fg(Color::Black),
                        VimMode::Insert => Style::default().bg(Color::Green).fg(Color::Black),
                        VimMode::Visual => Style::default().bg(Color::Blue).fg(Color::White),
                        VimMode::Command => Style::default().bg(Color::Yellow).fg(Color::Black),
                    }
                } else if self.target == Some((line_idx, col_idx)) {
                    // Cible
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                
                buf.set_string(x, y, &ch.to_string(), style);
            }
        }
    }
}
```

### 4. Créer le cheat sheet Vim
```rust
// src/ui/widgets/vim_cheatsheet.rs

pub struct VimCheatsheet;

impl VimCheatsheet {
    pub fn render_compact(area: Rect, buf: &mut Buffer, mode: VimMode) {
        let text = match mode {
            VimMode::Normal => "hjkl:nav | i:insert | v:visual | ::command | w/b/e:words",
            VimMode::Insert => "ESC:normal | Type to insert",
            VimMode::Visual => "ESC:normal | d:delete | y:yank | c:change",
            VimMode::Command => "ESC:cancel | Enter:execute",
        };
        
        buf.set_string(area.x, area.y, text, Style::default().fg(Color::Cyan));
    }
    
    pub fn render_expanded(area: Rect, buf: &mut Buffer) {
        let help_text = r#"
NORMAL MODE:
  h j k l     Move cursor left/down/up/right
  w           Jump to next word
  b           Jump to previous word
  e           Jump to end of word
  0 $         Jump to start/end of line
  gg G        Jump to start/end of file
  i           Enter insert mode
  a           Enter insert mode after cursor
  v           Enter visual mode
  :           Enter command mode
  u           Undo
  Ctrl+r      Redo

INSERT MODE:
  ESC         Return to normal mode

COMMAND MODE:
  :q          Quit
  :w          Save
  :number     Go to line number
"#;
        
        for (idx, line) in help_text.lines().enumerate() {
            let y = area.y + idx as u16;
            if y < area.bottom() {
                buf.set_string(area.x, y, line, Style::default().fg(Color::Gray));
            }
        }
    }
}
```

### 5. Créer les fichiers de leçons Vim
```toml
# data/lessons/vim/level_11.toml
id = "vim_level_11"
level = 11
category = "VimNavigation"
title = "hjkl Navigation"
description = "Learn to navigate with hjkl instead of arrow keys"
target_wpm = 0  # Not applicable for Vim
target_accuracy = 100.0
hints = [
    "h = left, j = down, k = up, l = right",
    "Keep your fingers on the home row!",
    "This is the foundation of Vim efficiency"
]
estimated_duration_minutes = 10

[[exercises]]
id = "hjkl_basics"
content = """Navigate to the X using hjkl

Start here: @
Go down...
Go right......X
"""
display_mode = "VimNavigation"
target_line_col = [3, 15]  # Line 4, column 16
hint = "Use j to go down, l to go right"

[[exercises]]
id = "hjkl_maze"
content = """Navigate through the maze:
#############
#@.........X#
#############
"""
display_mode = "VimNavigation"
target_line_col = [1, 12]
```

## 🎓 Critères d'Acceptation

- [x] Les exercices Vim se chargent correctement
- [x] Le curseur se déplace avec hjkl en mode Normal
- [x] 'i' passe en mode Insert (curseur vert)
- [x] Escape retourne en mode Normal
- [x] Le contenu est modifiable en mode Insert
- [x] ':q' et ':w' fonctionnent en mode Command
- [x] Le cheat sheet s'affiche et s'adapte au mode
- [x] La cible est visible (X verte)
- [x] L'exercice se valide quand on atteint la cible
- [x] Les numéros de ligne s'affichent
- [x] Le mode actuel est visible quelque part

**✅ Itération validée le 11/02/2026**

## 📚 Ressources

- [Vim Adventures](https://vim-adventures.com/)
- [Vimtutor](https://vimhelp.org/usr_01.txt.html#vimtutor)
- [Learn Vimscript the Hard Way](http://learnvimscriptthehardway.stevelosh.com/)

## 📝 Notes pour le Développeur

**Temps estimé:** 5-6 heures

**Points délicats:**
- La gestion des modes est complexe (state machine)
- Les commandes Vim peuvent être multi-caractères (gg, dw, etc.)
- Gérer les cas limites (curseur hors limites)

**Progression Vim suggérée:**
1. hjkl basique
2. w, b, e
3. 0, ^, $
4. gg, G
5. i, a, o
6. x, dd, dw
7. cw, cc
8. yy, p
9. u, Ctrl+R
10. /, n, N

**Prochaine étape:** Vim éditing (insert, delete, change).
