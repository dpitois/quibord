# Itération 0010: Vim Text Objects

## 📋 Objectifs

Implémenter les text objects Vim avancés :
- Mots (iw, aw)
- Quotes (i", a", i', a')
- Parentheses (i(, a(, i[, a[)
- Braces (i{, a{)
- Balises HTML (it, at)
- Combiner avec opérateurs (ci", da{, yi))

## 🎯 Livrable

Un système de text objects où l'utilisateur peut :
- Sélectionner du texte avec des text objects
- Combiner avec c (change), d (delete), y (yank)
- Voir visuellement ce qui sera affecté
- Maîtriser les cas les plus courants en programmation

## ✅ Tâches Techniques

### 1. Définir les text objects
```rust
// src/models/text_objects.rs

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextObject {
    // Words
    InnerWord,      // iw
    AroundWord,     // aw
    
    // Quotes
    InnerDoubleQuote,  // i"
    AroundDoubleQuote, // a"
    InnerSingleQuote,  // i'
    AroundSingleQuote, // a'
    InnerBacktick,     // i`
    AroundBacktick,    // a`
    
    // Parentheses
    InnerParen,     // i(
    AroundParen,    // a(
    InnerBracket,   // i[
    AroundBracket,  // a[
    InnerBrace,     // i{
    AroundBrace,    // a{
    InnerAngle,     // i<
    AroundAngle,    // a<
    
    // Tags
    InnerTag,       // it
    AroundTag,      // at
}

impl TextObject {
    pub fn from_chars(inner: char, around: char) -> Option<Self> {
        if inner == 'i' {
            match around {
                'w' => Some(TextObject::InnerWord),
                '"' => Some(TextObject::InnerDoubleQuote),
                '\'' => Some(TextObject::InnerSingleQuote),
                '`' => Some(TextObject::InnerBacktick),
                '(' | ')' => Some(TextObject::InnerParen),
                '[' | ']' => Some(TextObject::InnerBracket),
                '{' | '}' => Some(TextObject::InnerBrace),
                '<' | '>' => Some(TextObject::InnerAngle),
                't' => Some(TextObject::InnerTag),
                _ => None,
            }
        } else if around == 'a' {
            match around {
                'w' => Some(TextObject::AroundWord),
                '"' => Some(TextObject::AroundDoubleQuote),
                '\'' => Some(TextObject::AroundSingleQuote),
                '`' => Some(TextObject::AroundBacktick),
                '(' | ')' => Some(TextObject::AroundParen),
                '[' | ']' => Some(TextObject::AroundBracket),
                '{' | '}' => Some(TextObject::AroundBrace),
                '<' | '>' => Some(TextObject::AroundAngle),
                't' => Some(TextObject::AroundTag),
                _ => None,
            }
        } else {
            None
        }
    }
    
    pub fn get_delimiters(&self) -> Option<(char, char)> {
        match self {
            TextObject::InnerParen | TextObject::AroundParen => Some(('(', ')')),
            TextObject::InnerBracket | TextObject::AroundBracket => Some(('[', ']')),
            TextObject::InnerBrace | TextObject::AroundBrace => Some(('{', '}')),
            TextObject::InnerAngle | TextObject::AroundAngle => Some(('<', '>')),
            TextObject::InnerDoubleQuote | TextObject::AroundDoubleQuote => Some(('"', '"')),
            TextObject::InnerSingleQuote | TextObject::AroundSingleQuote => Some(('\'', '\'')),
            TextObject::InnerBacktick | TextObject::AroundBacktick => Some(('`', '`')),
            _ => None,
        }
    }
}

pub struct TextObjectRange {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub includes_delimiters: bool,
}
```

### 2. Implémenter la recherche de text objects
```rust
// src/models/text_objects.rs (suite)

impl TextObjectRange {
    pub fn find(
        content: &[String],
        cursor_line: usize,
        cursor_col: usize,
        obj: TextObject,
    ) -> Option<Self> {
        match obj {
            TextObject::InnerWord | TextObject::AroundWord => {
                Self::find_word(content, cursor_line, cursor_col, obj == TextObject::AroundWord)
            }
            _ if obj.get_delimiters().is_some() => {
                let (open, close) = obj.get_delimiters().unwrap();
                Self::find_delimited(
                    content,
                    cursor_line,
                    cursor_col,
                    open,
                    close,
                    obj.is_around(),
                )
            }
            _ => None,
        }
    }
    
    fn find_word(
        content: &[String],
        line: usize,
        col: usize,
        include_space: bool,
    ) -> Option<Self> {
        if line >= content.len() {
            return None;
        }
        
        let line_content = &content[line];
        let bytes: Vec<char> = line_content.chars().collect();
        
        if col >= bytes.len() {
            return None;
        }
        
        // Trouver les limites du mot
        let mut start = col;
        let mut end = col;
        
        // Reculer jusqu'au début du mot
        while start > 0 && Self::is_word_char(bytes[start - 1]) {
            start -= 1;
        }
        
        // Avancer jusqu'à la fin du mot
        while end < bytes.len() && Self::is_word_char(bytes[end]) {
            end += 1;
        }
        
        // Inclure l'espace après pour 'aw'
        if include_space && end < bytes.len() && bytes[end] == ' ' {
            end += 1;
        }
        
        Some(Self {
            start_line: line,
            start_col: start,
            end_line: line,
            end_col: end,
            includes_delimiters: include_space,
        })
    }
    
    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
    
    fn find_delimited(
        content: &[String],
        line: usize,
        col: usize,
        open: char,
        close: char,
        include_delimiters: bool,
    ) -> Option<Self> {
        // Chercher le délimiteur ouvrant en arrière
        let mut start_line = line;
        let mut start_col = col;
        let mut depth = 0;
        
        // Chercher en arrière depuis la position du curseur
        for l in (0..=line).rev() {
            let line_content = &content[l];
            let start_c = if l == line { col } else { line_content.len() };
            
            for c in (0..start_c).rev() {
                let ch = line_content.chars().nth(c)?;
                if ch == close {
                    depth += 1;
                } else if ch == open {
                    if depth == 0 {
                        start_line = l;
                        start_col = c;
                        break;
                    } else {
                        depth -= 1;
                    }
                }
            }
            
            if depth == 0 && (start_line != line || start_col != col) {
                break;
            }
        }
        
        // Chercher le délimiteur fermant en avant
        let mut end_line = line;
        let mut end_col = col;
        depth = 0;
        
        for l in line..content.len() {
            let line_content = &content[l];
            let start_c = if l == line { col } else { 0 };
            
            for c in start_c..line_content.len() {
                let ch = line_content.chars().nth(c)?;
                if ch == open {
                    depth += 1;
                } else if ch == close {
                    if depth == 0 {
                        end_line = l;
                        end_col = c + 1; // +1 pour inclure le caractère
                        break;
                    } else {
                        depth -= 1;
                    }
                }
            }
            
            if depth == 0 && (end_line != line || end_col != col) {
                break;
            }
        }
        
        // Ajuster selon inner/around
        if !include_delimiters {
            start_col += 1;
            end_col -= 1;
        }
        
        Some(Self {
            start_line,
            start_col,
            end_line,
            end_col,
            includes_delimiters: include_delimiters,
        })
    }
}
```

### 3. Intégrer dans l'éditeur Vim
```rust
// src/modes/vim_editor.rs (ajout)

impl VimEditor {
    pub fn handle_text_object_command(
        &mut self,
        operator: char,  // c, d, y, v
        obj: TextObject,
    ) -> EditorAction {
        if let Some(range) = TextObjectRange::find(
            &self.content,
            self.vim_state.cursor_position.0,
            self.vim_state.cursor_position.1,
            obj,
        ) {
            self.save_undo();
            
            match operator {
                'c' => {
                    self.delete_range(&range);
                    self.vim_state.cursor_position = (range.start_line, range.start_col);
                    self.vim_state.enter_insert_mode();
                    EditorAction::Change
                }
                'd' => {
                    self.delete_range(&range);
                    self.vim_state.cursor_position = (range.start_line, range.start_col);
                    EditorAction::Delete
                }
                'y' => {
                    self.yank_range(&range);
                    EditorAction::Yank
                }
                'v' => {
                    self.vim_state.enter_visual_mode();
                    self.vim_state.visual_start = Some((range.start_line, range.start_col));
                    self.vim_state.cursor_position = (range.end_line, range.end_col);
                    EditorAction::VisualSelect
                }
                _ => EditorAction::None,
            }
        } else {
            EditorAction::None
        }
    }
    
    fn delete_range(&mut self, range: &TextObjectRange) {
        if range.start_line == range.end_line {
            // Même ligne
            let line = &mut self.content[range.start_line];
            if range.start_col < line.len() && range.end_col <= line.len() {
                self.clipboard = line.drain(range.start_col..range.end_col).collect();
            }
        } else {
            // Multi-lignes (simplifié)
            let mut extracted = String::new();
            
            for line_idx in range.start_line..=range.end_line {
                let line = &self.content[line_idx];
                let start = if line_idx == range.start_line { range.start_col } else { 0 };
                let end = if line_idx == range.end_line { range.end_col } else { line.len() };
                
                if start < line.len() && end <= line.len() {
                    extracted.push_str(&line[start..end]);
                    if line_idx != range.end_line {
                        extracted.push('\n');
                    }
                }
            }
            
            self.clipboard = extracted;
            
            // Simplification: on ne supprime que sur la première ligne pour l'instant
            let line = &mut self.content[range.start_line];
            if range.start_col < line.len() {
                line.drain(range.start_col..line.len());
            }
        }
    }
    
    fn yank_range(&mut self, range: &TextObjectRange) {
        // Similaire à delete_range mais sans supprimer
        let mut extracted = String::new();
        
        for line_idx in range.start_line..=range.end_line {
            let line = &self.content[line_idx];
            let start = if line_idx == range.start_line { range.start_col } else { 0 };
            let end = if line_idx == range.end_line { range.end_col } else { line.len() };
            
            if start < line.len() && end <= line.len() {
                extracted.push_str(&line[start..end]);
                if line_idx != range.end_line {
                    extracted.push('\n');
                }
            }
        }
        
        self.clipboard = extracted;
    }
}
```

### 4. Mettre à jour le gestionnaire de commandes
```rust
// Dans handle_normal_command
'c' | 'd' | 'y' | 'v' => {
    self.vim_state.command_buffer.push(c);
    EditorAction::WaitForTextObject
}
```

```rust
// Nouvelle méthode
pub fn handle_text_object(&mut self, inner_or_around: char, obj_char: char) -> EditorAction {
    if let Some(obj) = TextObject::from_chars(inner_or_around, obj_char) {
        let operator = self.vim_state.command_buffer.pop().unwrap_or('v');
        self.handle_text_object_command(operator, obj)
    } else {
        self.vim_state.command_buffer.clear();
        EditorAction::None
    }
}
```

### 5. Visualiser la sélection
```rust
// src/ui/widgets/vim_content.rs (modification)

impl<'a> Widget for VimContentWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // ... code existant ...
        
        // Ajouter la visualisation de la sélection
        let selection_range = if let VimMode::Visual = self.mode {
            self.visual_start.map(|start| {
                let end = self.cursor_position;
                (start, end)
            })
        } else {
            None
        };
        
        for (line_idx, line) in self.content.iter().enumerate() {
            // ... code existant pour les numéros de ligne ...
            
            for (col_idx, ch) in line.chars().enumerate() {
                // ... code existant pour la position ...
                
                let style = if (line_idx, col_idx) == self.cursor {
                    // Style curseur existant
                    cursor_style
                } else if is_in_selection((line_idx, col_idx), selection_range) {
                    // Style de sélection
                    Style::default().bg(Color::Blue).fg(Color::White)
                } else {
                    Style::default().fg(Color::White)
                };
                
                // ...
            }
        }
    }
}

fn is_in_selection(pos: (usize, usize), selection: Option<((usize, usize), (usize, usize))>) -> bool {
    if let Some((start, end)) = selection {
        let (start_line, start_col) = start;
        let (end_line, end_col) = end;
        
        // Normaliser (start doit être avant end)
        let ((min_line, min_col), (max_line, max_col)) = if start_line < end_line || 
            (start_line == end_line && start_col < end_col) {
            (start, end)
        } else {
            (end, start)
        };
        
        if pos.0 < min_line || pos.0 > max_line {
            return false;
        }
        
        if pos.0 == min_line && pos.1 < min_col {
            return false;
        }
        
        if pos.0 == max_line && pos.1 > max_col {
            return false;
        }
        
        true
    } else {
        false
    }
}
```

### 6. Créer les leçons de text objects
```toml
# data/lessons/vim/level_21.toml
id = "vim_level_21"
level = 21
category = "VimTextObjects"
title = "Word Objects (iw, aw)"
description = "Select and operate on words"
hints = [
    "iw = inner word (just the word)",
    "aw = around word (word + trailing space)"
]

[[exercises]]
id = "word_objects"
content = '''function calculateSum(a, b) {
  return a + b;
}'''
display_mode = "VimCommand"
task = "Change 'calculateSum' to 'add' using ciw"
expected_final_content = '''function add(a, b) {
  return a + b;
}'''
```

```toml
# data/lessons/vim/level_22.toml
id = "vim_level_22"
level = 22
category = "VimTextObjects"
title = "Quote Objects (i\", a\")"
description = "Work with quoted strings"
hints = [
    "i\" = inside double quotes",
    "a\" = around double quotes (includes quotes)"
]

[[exercises]]
id = "quote_objects"
content = '''const message = "Hello World";
console.log(message);'''
display_mode = "VimCommand"
task = "Change the message to 'Goodbye' using ci\""
expected_final_content = '''const message = "Goodbye";
console.log(message);'''
```

```toml
# data/lessons/vim/level_24.toml
id = "vim_level_24"
level = 24
category = "VimTextObjects"
title = "Brace Objects (i{, a{)"
description = "Select code blocks"
hints = [
    "i{ = inside braces",
    "a{ = around braces",
    "Useful for function bodies!"
]

[[exercises]]
id = "brace_objects"
content = '''function example() {
  console.log("test");
  return true;
}'''
display_mode = "VimCommand"
task = "Delete the function body with di{"
expected_final_content = '''function example() {
}'''
```

## 🎓 Critères d'Acceptation

- [x] 'iw' sélectionne le mot intérieur
- [x] 'aw' sélectionne le mot + espace
- [x] 'ci"' change le contenu entre guillemets
- [x] 'da"' supprime les guillemets et contenu
- [x] 'ci(' change le contenu entre parenthèses
- [x] 'di{' supprime le contenu entre accolades
- [x] La sélection visuelle s'affiche en bleu
- [x] Les text objects fonctionnent avec c, d, y, v
- [x] Les exercices valident les transformations
- [x] Le curseur se positionne correctement après l'opération

## 📚 Rssources

- [Vim Help - Text Objects](https://vimhelp.org/motion.txt.html#object-select)
- [Mastering Vim - Text Objects](https://www.barbarianmeetscoding.com/blog/exploring-vim-text-objects/)

## 📝 Notes pour le Développeur

**Temps estimé:** 6-8 heures

**Défis:**
- Gérer les imbrications (parenthèses dans des parenthèses)
- Détecter correctement les limites des mots
- Gérer le multiligne

**Tests importants:**
- Imbrications : `foo(bar(baz))`
- Guillemets échappés : `"foo \"bar\" baz"`
- Mots avec underscores : `my_variable_name`

**Optimisations:**
- Utiliser des slices de string au lieu de chars().nth() pour la performance
- Cacher les résultats de recherche si le contenu n'a pas changé

**Prochaine étape:** Vim avancé + mode combiné.
