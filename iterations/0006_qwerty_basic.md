# Itération 0006: Mode QWERTY Basique

## 📋 Objectifs

Implémenter le mode d'entraînement QWERTY de base :
- Affichage du texte à taper
- Zone de saisie avec validation en temps réel
- Calcul de WPM (mots par minute)
- Calcul de la précision
- Détection des erreurs
- Indicateurs de progression

## 🎯 Livrable

Un mode QWERTY fonctionnel où l'utilisateur peut :
- Voir le texte à reproduire
- Taper et voir ses erreurs en temps réel
- Voir son WPM et sa précision
- Passer à l'exercice suivant
- Recommencer l'exercice actuel

## ✅ Tâches Techniques

### 1. Créer le mode QWERTY
```rust
// src/modes/qwerty_mode.rs
use crate::models::{Lesson, Exercise};

pub struct QwertyMode {
    lesson: Lesson,
    current_exercise_idx: usize,
    user_input: String,
    errors: Vec<KeyError>,
    start_time: Option<Instant>,
    is_complete: bool,
}

pub struct KeyError {
    pub position: usize,
    pub expected: char,
    pub pressed: char,
    pub timestamp: Instant,
}

impl QwertyMode {
    pub fn new(lesson: Lesson) -> Self {
        Self {
            lesson,
            current_exercise_idx: 0,
            user_input: String::new(),
            errors: Vec::new(),
            start_time: None,
            is_complete: false,
        }
    }
    
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
    }
    
    pub fn handle_input(&mut self, c: char) {
        if self.start_time.is_none() {
            self.start();
        }
        
        let exercise = self.current_exercise();
        let position = self.user_input.len();
        
        if let Some(expected) = exercise.content.chars().nth(position) {
            if c == expected {
                self.user_input.push(c);
                self.check_completion();
            } else {
                self.errors.push(KeyError {
                    position,
                    expected,
                    pressed: c,
                    timestamp: Instant::now(),
                });
            }
        }
    }
    
    pub fn handle_backspace(&mut self) {
        self.user_input.pop();
    }
    
    fn check_completion(&mut self) {
        let exercise = self.current_exercise();
        if self.user_input.len() >= exercise.content.len() {
            self.is_complete = true;
        }
    }
    
    pub fn next_exercise(&mut self) -> bool {
        if self.current_exercise_idx + 1 < self.lesson.exercises.len() {
            self.current_exercise_idx += 1;
            self.reset_current_exercise();
            true
        } else {
            false
        }
    }
    
    pub fn reset_current_exercise(&mut self) {
        self.user_input.clear();
        self.errors.clear();
        self.start_time = None;
        self.is_complete = false;
    }
    
    pub fn calculate_wpm(&self) -> f64 {
        if let Some(start) = self.start_time {
            let elapsed = start.elapsed().as_secs_f64() / 60.0;
            if elapsed > 0.0 {
                let chars = self.user_input.len() as f64;
                let words = chars / 5.0;
                return words / elapsed;
            }
        }
        0.0
    }
    
    pub fn calculate_accuracy(&self) -> f64 {
        let total = self.user_input.len() + self.errors.len();
        if total == 0 {
            return 100.0;
        }
        let correct = self.user_input.len() as f64;
        (correct / total as f64) * 100.0
    }
}
```

### 2. Créer le widget de texte à taper
```rust
// src/ui/widgets/typing_area.rs
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Widget,
};

pub struct TypingArea<'a> {
    target: &'a str,
    input: &'a str,
    errors: &'a [KeyError],
}

impl<'a> TypingArea<'a> {
    pub fn new(target: &'a str, input: &'a str, errors: &'a [KeyError]) -> Self {
        Self { target, input, errors }
    }
}

impl<'a> Widget for TypingArea<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut lines = Vec::new();
        let mut current_line = Vec::new();
        let mut x = 0u16;
        
        for (idx, target_char) in self.target.chars().enumerate() {
            let style = if idx < self.input.len() {
                // Caractère déjà tapé
                let input_char = self.input.chars().nth(idx).unwrap();
                if input_char == target_char {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default().fg(Color::Red).add_modifier(Modifier::UNDERLINED)
                }
            } else if idx == self.input.len() {
                // Caractère attendu (curseur)
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                // Caractère à venir
                Style::default().fg(Color::Gray)
            };
            
            current_line.push(Span::styled(target_char.to_string(), style));
            x += 1;
            
            // Wrap à la fin de la ligne
            if x >= area.width {
                lines.push(Line::from(current_line));
                current_line = Vec::new();
                x = 0;
            }
        }
        
        if !current_line.is_empty() {
            lines.push(Line::from(current_line));
        }
        
        // Rendre les lignes
        for (idx, line) in lines.iter().enumerate() {
            if area.y + idx as u16 < area.bottom() {
                buf.set_line(area.x, area.y + idx as u16, line, area.width);
            }
        }
    }
}
```

### 3. Créer la vue complète du mode QWERTY
```rust
// src/modes/qwerty_mode.rs (suite)

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    widgets::{Block, Borders, Paragraph, Gauge},
    style::{Color, Style},
    text::Text,
    Frame,
};

impl QwertyMode {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),   // Header avec stats
                Constraint::Min(5),      // Texte à taper
                Constraint::Length(10),  // Clavier
                Constraint::Length(3),   // Footer
            ])
            .split(area);
        
        // Header avec stats
        let wpm = self.calculate_wpm();
        let accuracy = self.calculate_accuracy();
        let header_text = format!(
            "{} | WPM: {:.1} | Accuracy: {:.1}% | Progress: {}/{}",
            self.lesson.title,
            wpm,
            accuracy,
            self.current_exercise_idx + 1,
            self.lesson.exercises.len()
        );
        
        let header = Paragraph::new(header_text)
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(header, main_layout[0]);
        
        // Zone de texte
        let exercise = self.current_exercise();
        let text_block = Block::default()
            .title("Type this text")
            .borders(Borders::ALL);
        let text_area = text_block.inner(main_layout[1]);
        frame.render_widget(text_block, main_layout[1]);
        
        let typing_area = TypingArea::new(
            &exercise.content,
            &self.user_input,
            &self.errors
        );
        frame.render_widget(typing_area, text_area);
        
        // Clavier
        let next_key = exercise.content.chars().nth(self.user_input.len());
        let error_chars: Vec<char> = self.errors.iter()
            .map(|e| e.pressed)
            .collect();
        
        let keyboard = KeyboardWidget::new()
            .highlight(next_key)
            .with_errors(error_chars);
        
        let keyboard_block = Block::default()
            .title("Keyboard")
            .borders(Borders::ALL);
        let keyboard_area = keyboard_block.inner(main_layout[2]);
        frame.render_widget(keyboard_block, main_layout[2]);
        frame.render_widget(keyboard, keyboard_area);
        
        // Footer
        let footer_text = if self.is_complete {
            "Exercise complete! Press Enter for next, R to retry, Esc to menu"
        } else {
            "Type the text above | Esc: Menu | Backspace: Delete"
        };
        
        let footer = Paragraph::new(footer_text)
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(footer, main_layout[3]);
    }
}
```

### 4. Gestion des événements
```rust
impl QwertyMode {
    pub fn handle_key_event(&mut self, key: KeyEvent) -> QwertyAction {
        match key.code {
            KeyCode::Char(c) => {
                self.handle_input(c);
                QwertyAction::Continue
            }
            KeyCode::Backspace => {
                self.handle_backspace();
                QwertyAction::Continue
            }
            KeyCode::Enter if self.is_complete => {
                if self.next_exercise() {
                    QwertyAction::Continue
                } else {
                    QwertyAction::LessonComplete
                }
            }
            KeyCode::Char('r') if self.is_complete => {
                self.reset_current_exercise();
                QwertyAction::Continue
            }
            KeyCode::Esc => QwertyAction::BackToMenu,
            _ => QwertyAction::Continue,
        }
    }
}

pub enum QwertyAction {
    Continue,
    LessonComplete,
    BackToMenu,
}
```

## 🎓 Critères d'Acceptation

- [x] Le texte à taper s'affiche correctement
- [x] Les caractères corrects apparaissent en vert
- [x] Les erreurs apparaissent en rouge souligné
- [x] Le caractère attendu est surligné en jaune
- [x] Le WPM se met à jour en temps réel
- [x] La précision est calculée correctement
- [x] Backspace fonctionne pour corriger
- [x] Le clavier montre la prochaine touche
- [x] Les erreurs apparaissent sur le clavier
- [x] Message de fin d'exercice
- [x] Passage à l'exercice suivant avec Enter
- [x] Recommencer avec 'R'
- [x] Retour au menu avec Escape

**✅ Itération validée le 10/02/2026**

## 📚 Ressources

- [Instant](https://doc.rust-lang.org/std/time/struct.Instant.html)
- [WPM Calculation](https://www.speedtypingonline.com/typing-equations)
- [Ratatui Gauge](https://docs.rs/ratatui/latest/ratatui/widgets/struct.Gauge.html)

## 📝 Notes pour le Développeur

**Temps estimé:** 4-5 heures

**Calcul WPM standard:**
- 1 mot = 5 caractères (moyenne)
- WPM = (caractères / 5) / (temps en minutes)

**Gestion des erreurs:**
- Stocker toutes les erreurs pour analyse
- Compter les erreurs dans la précision
- Ne pas empêcher la progression sur erreur

**Optimisation:**
- Utiliser `String::with_capacity()` pour éviter les reallocations
- Cacher le calcul de WPM (toutes les secondes, pas à chaque touche)

**Debugging:**
```rust
eprintln!("Input: {:?}", self.user_input);
eprintln!("Errors: {:?}", self.errors.len());
```

**Prochaine étape:** Système de statistiques et persistance des progrès.
