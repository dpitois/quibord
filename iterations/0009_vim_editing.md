# Itération 0009: Vim Editing (Insert, Delete, Change)

## 📋 Objectifs

Implémenter les commandes d'édition Vim essentielles :
- Modes d'insertion (i, I, a, A, o, O)
- Suppression (x, dd, dw, d$, d0)
- Changement (r, cw, cc, C)
- Copier/Coller (yy, p, P)
- Annuler/Répéter (u, Ctrl+R, .)

## 🎯 Livrable

Un mode Vim complet où l'utilisateur peut :
- Entrer dans différents modes d'insertion
- Supprimer du texte avec des commandes Vim
- Changer du texte efficacement
- Utiliser le système de registers (copier/coller)
- Annuler et répéter des actions
- Compléter des exercices d'édition

## ✅ Tâches Techniques

### 1. Étendre VimState avec l'édition
```rust
// src/models/vim_state.rs (extensions)

use std::collections::HashMap;

pub struct VimState {
    pub mode: VimMode,
    pub cursor_position: (usize, usize),
    pub command_buffer: String,
    pub last_command: Option<String>,
    pub visual_start: Option<(usize, usize)>,
    pub registers: HashMap<char, String>,
    pub undo_stack: Vec<EditorState>,
    pub redo_stack: Vec<EditorState>,
}

#[derive(Clone)]
pub struct EditorState {
    pub content: Vec<String>,
    pub cursor: (usize, usize),
}

impl VimState {
    pub fn save_undo_state(&mut self, content: &[String]) {
        self.undo_stack.push(EditorState {
            content: content.to_vec(),
            cursor: self.cursor_position,
        });
        // Limiter la taille de l'historique
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
    }
    
    pub fn undo(&mut self) -> Option<EditorState> {
        if let Some(state) = self.undo_stack.pop() {
            self.redo_stack.push(EditorState {
                content: self.content.clone(), // Nécessite de stocker content dans VimState
                cursor: self.cursor_position,
            });
            Some(state)
        } else {
            None
        }
    }
    
    pub fn redo(&mut self) -> Option<EditorState> {
        self.redo_stack.pop()
    }
}
```

### 2. Implémenter les commandes d'édition
```rust
// src/modes/vim_editor.rs

pub struct VimEditor {
    content: Vec<String>,
    vim_state: VimState,
    clipboard: String, // Register par défaut
}

impl VimEditor {
    pub fn handle_normal_command(&mut self, c: char) -> EditorAction {
        match c {
            // Insertion
            'i' => {
                self.vim_state.enter_insert_mode();
                EditorAction::EnterInsert
            }
            'I' => {
                self.vim_state.cursor_position.1 = 0;
                self.vim_state.enter_insert_mode();
                EditorAction::EnterInsert
            }
            'a' => {
                self.move_right();
                self.vim_state.enter_insert_mode();
                EditorAction::EnterInsert
            }
            'A' => {
                let line_len = self.current_line().len();
                self.vim_state.cursor_position.1 = line_len;
                self.vim_state.enter_insert_mode();
                EditorAction::EnterInsert
            }
            'o' => {
                self.save_undo();
                let line = self.vim_state.cursor_position.0 + 1;
                self.content.insert(line, String::new());
                self.vim_state.cursor_position = (line, 0);
                self.vim_state.enter_insert_mode();
                EditorAction::EnterInsert
            }
            'O' => {
                self.save_undo();
                let line = self.vim_state.cursor_position.0;
                self.content.insert(line, String::new());
                self.vim_state.cursor_position = (line, 0);
                self.vim_state.enter_insert_mode();
                EditorAction::EnterInsert
            }
            
            // Suppression
            'x' => {
                self.save_undo();
                self.delete_char();
                EditorAction::Delete
            }
            'd' => {
                self.vim_state.command_buffer.push('d');
                EditorAction::WaitForMotion
            }
            
            // Changement
            'r' => {
                self.vim_state.command_buffer.push('r');
                EditorAction::WaitForChar
            }
            'c' => {
                self.vim_state.command_buffer.push('c');
                EditorAction::WaitForMotion
            }
            'C' => {
                self.save_undo();
                self.change_to_end_of_line();
                self.vim_state.enter_insert_mode();
                EditorAction::Change
            }
            
            // Copier/Coller
            'y' => {
                self.vim_state.command_buffer.push('y');
                EditorAction::WaitForMotion
            }
            'p' => {
                self.save_undo();
                self.paste_after();
                EditorAction::Paste
            }
            'P' => {
                self.save_undo();
                self.paste_before();
                EditorAction::Paste
            }
            
            // Annuler/Répéter
            'u' => {
                if let Some(state) = self.vim_state.undo() {
                    self.content = state.content;
                    self.vim_state.cursor_position = state.cursor;
                }
                EditorAction::Undo
            }
            // Ctrl+R géré séparément pour le redo
            
            _ => EditorAction::None,
        }
    }
    
    fn handle_motion(&mut self, motion: char) -> EditorAction {
        let cmd = format!("{}{}", self.vim_state.command_buffer, motion);
        self.vim_state.command_buffer.clear();
        
        match cmd.as_str() {
            "dd" => {
                self.save_undo();
                self.delete_line();
                EditorAction::DeleteLine
            }
            "dw" => {
                self.save_undo();
                self.delete_word();
                EditorAction::DeleteWord
            }
            "d$" | "D" => {
                self.save_undo();
                self.delete_to_end_of_line();
                EditorAction::DeleteToEnd
            }
            "d0" => {
                self.save_undo();
                self.delete_to_start_of_line();
                EditorAction::DeleteToStart
            }
            "cw" => {
                self.save_undo();
                self.change_word();
                self.vim_state.enter_insert_mode();
                EditorAction::ChangeWord
            }
            "cc" => {
                self.save_undo();
                self.change_line();
                self.vim_state.enter_insert_mode();
                EditorAction::ChangeLine
            }
            "yy" => {
                self.yank_line();
                EditorAction::YankLine
            }
            "yw" => {
                self.yank_word();
                EditorAction::YankWord
            }
            _ => EditorAction::None,
        }
    }
    
    fn delete_line(&mut self) {
        let line = self.vim_state.cursor_position.0;
        if line < self.content.len() {
            self.clipboard = self.content.remove(line);
            if self.content.is_empty() {
                self.content.push(String::new());
            }
            if line >= self.content.len() {
                self.vim_state.cursor_position.0 = self.content.len() - 1;
            }
        }
    }
    
    fn delete_word(&mut self) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            if let Some(end) = line_content[col..].find(' ') {
                self.clipboard = line_content.drain(col..col+end).collect();
            } else {
                self.clipboard = line_content.split_off(col);
            }
        }
    }
    
    fn delete_to_end_of_line(&mut self) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            self.clipboard = line_content.split_off(col);
        }
    }
    
    fn change_word(&mut self) {
        self.delete_word();
    }
    
    fn change_line(&mut self) {
        let line = self.vim_state.cursor_position.0;
        if line < self.content.len() {
            self.clipboard = std::mem::take(&mut self.content[line]);
            self.vim_state.cursor_position.1 = 0;
        }
    }
    
    fn yank_line(&mut self) {
        let line = self.vim_state.cursor_position.0;
        if line < self.content.len() {
            self.clipboard = self.content[line].clone();
        }
    }
    
    fn yank_word(&mut self) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &self.content[line];
            if let Some(end) = line_content[col..].find(' ') {
                self.clipboard = line_content[col..col+end].to_string();
            } else {
                self.clipboard = line_content[col..].to_string();
            }
        }
    }
    
    fn paste_after(&mut self) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            if col < line_content.len() {
                line_content.insert_str(col + 1, &self.clipboard);
            } else {
                line_content.push_str(&self.clipboard);
            }
        }
    }
    
    fn paste_before(&mut self) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            line_content.insert_str(col, &self.clipboard);
        }
    }
    
    fn handle_replace(&mut self, c: char) -> EditorAction {
        self.vim_state.command_buffer.clear();
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            if col < line_content.len() {
                line_content.replace_range(col..col+1, &c.to_string());
            }
        }
        EditorAction::Replace
    }
}

pub enum EditorAction {
    None,
    EnterInsert,
    Delete,
    DeleteLine,
    DeleteWord,
    DeleteToEnd,
    DeleteToStart,
    Change,
    ChangeWord,
    ChangeLine,
    YankLine,
    YankWord,
    Paste,
    Undo,
    Redo,
    Replace,
    WaitForMotion,
    WaitForChar,
}
```

### 3. Créer les exercices d'édition
```toml
# data/lessons/vim/level_16.toml
id = "vim_level_16"
level = 16
category = "VimEditing"
title = "Insert Mode Variations"
description = "Learn all the ways to enter insert mode"
target_wpm = 0
target_accuracy = 100.0
hints = [
    "i = insert at cursor",
    "I = insert at start of line",
    "a = append after cursor",
    "A = append at end of line",
    "o = open new line below",
    "O = open new line above"
]
estimated_duration_minutes = 8

[[exercises]]
id = "insert_variations"
content = """var x = 10
var y = 20"""
display_mode = "VimCommand"
task = "Change both 'var' to 'const' using efficient insert commands"
expected_final_content = """const x = 10
const y = 20"""
hint = "Use I to insert at start of line, then cw to change word"
```

```toml
# data/lessons/vim/level_17.toml
id = "vim_level_17"
level = 17
category = "VimEditing"
title = "Deletion Commands"
description = "Master x, dd, dw, and other deletion commands"
hints = [
    "x = delete character under cursor",
    "dd = delete entire line",
    "dw = delete word",
    "d$ = delete to end of line",
    "d0 = delete to start of line"
]

[[exercises]]
id = "delete_practice"
content = """This line should be deleted
Delete the word unnecessary here
Remove everything from here to end"""
display_mode = "VimCommand"
task = "Practice various deletion commands on this text"
```

```toml
# data/lessons/vim/level_19.toml
id = "vim_level_19"
level = 19
category = "VimEditing"
title = "Yank and Paste"
description = "Copy and paste Vim style"
hints = [
    "yy = yank (copy) entire line",
    "yw = yank word",
    "p = paste after cursor",
    "P = paste before cursor"
]

[[exercises]]
id = "yank_paste"
content = """First line to copy
Second line"""
display_mode = "VimCommand"
task = "Copy the first line and paste it after the second line"
expected_final_content = """First line to copy
Second line
First line to copy"""
```

### 4. Validation des exercices
```rust
impl VimLessonMode {
    fn check_completion(&mut self) {
        let exercise = &self.lesson.exercises[self.current_exercise_idx];
        
        match exercise.display_mode {
            DisplayMode::VimCommand => {
                // Vérifier si le contenu final correspond
                if let Some(expected) = &exercise.expected_final_content {
                    let actual = self.content.join("\n");
                    self.completed = actual == *expected;
                }
            }
            DisplayMode::VimNavigation => {
                // Vérifier si la position cible est atteinte
                if let Some(target) = self.target_position {
                    self.completed = self.vim_state.cursor_position == target;
                }
            }
            _ => {}
        }
    }
}
```

## 🎓 Critères d'Acceptation

- [ ] 'i', 'I', 'a', 'A', 'o', 'O' fonctionnent correctement
- [ ] 'x' supprime le caractère sous le curseur
- [ ] 'dd' supprime toute la ligne
- [ ] 'dw' supprime jusqu'à la fin du mot
- [ ] 'd$' supprime jusqu'à la fin de la ligne
- [ ] 'cw' change le mot et passe en mode Insert
- [ ] 'cc' change toute la ligne
- [ ] 'yy' copie la ligne
- [ ] 'p' colle après le curseur
- [ ] 'P' colle avant le curseur
- [ ] 'u' annule la dernière action
- [ ] Ctrl+R rétablit l'action annulée
- [ ] 'r' remplace un caractère
- [ ] Les exercices valident les transformations
- [ ] Les commandes multi-caractères (dw, cw, etc.) fonctionnent

## 📚 Ressources

- [Vim Help - Deleting](https://vimhelp.org/usr_04.txt.html#04.5)
- [Vim Help - Copy and Paste](https://vimhelp.org/usr_04.txt.html#04.7)
- [Vim Help - Undo and Redo](https://vimhelp.org/usr_02.txt.html#02.5)

## 📝 Notes pour le Développeur

**Temps estimé:** 6-8 heures

**Complexité:**
- Les commandes Vim sont un langage (opérateur + motion)
- Certaines commandes nécessitent de mémoriser un état (attendre motion)
- L'undo/redo nécessite de stocker des snapshots

**Architecture recommandée:**
- Garder VimState pour l'état du curseur et mode
- VimEditor pour les opérations sur le contenu
- VimLessonMode pour orchestrer les exercices

**Testing:**
```rust
#[test]
fn test_delete_word() {
    let mut editor = VimEditor::new(vec!["hello world".to_string()]);
    editor.cursor_position = (0, 0);
    editor.handle_normal_command('d');
    editor.handle_motion('w');
    assert_eq!(editor.content[0], "world");
}
```

**Prochaine étape:** Vim Text Objects (iw, a", i{, etc.).
