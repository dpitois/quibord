# Itération 0004: Widget Clavier Visuel

## 📋 Objectifs

Créer un widget clavier QWERTY interactif qui affiche :
- La disposition QWERTY complète en ASCII art
- La touche attendue surlignée
- Les erreurs de frappe visibles
- Optionnellement un overlay AZERTY pour comparaison

## 🎯 Livrable

Un widget `KeyboardWidget` qui :
- Affiche un clavier QWERTY en 4 rangées
- Surligne la prochaine touche à presser
- Montre les erreurs récentes
- S'adapte à la taille disponible
- Peut afficher les équivalents AZERTY

## ✅ Tâches Techniques

### 1. Définir la structure du widget
```rust
// src/ui/widgets/keyboard.rs
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};

pub struct KeyboardWidget {
    highlight_key: Option<char>,
    recent_errors: Vec<char>,
    show_azerty_overlay: bool,
}

impl KeyboardWidget {
    pub fn new() -> Self {
        Self {
            highlight_key: None,
            recent_errors: Vec::new(),
            show_azerty_overlay: false,
        }
    }
    
    pub fn highlight(mut self, key: char) -> Self {
        self.highlight_key = Some(key);
        self
    }
    
    pub fn with_errors(mut self, errors: Vec<char>) -> Self {
        self.recent_errors = errors;
        self
    }
    
    pub fn show_azerty(mut self, show: bool) -> Self {
        self.show_azerty_overlay = show;
        self
    }
}
```

### 2. Implémenter le rendu du clavier
```rust
impl Widget for KeyboardWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Définir les 4 rangées du clavier QWERTY
        let row1 = ['`', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='];
        let row2 = ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', '[', ']', '\\'];
        let row3 = ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';', '\''];
        let row4 = ['z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '/'];
        
        let rows = vec![row1, row2, row3, row4];
        
        // Centrer le clavier dans la zone
        let keyboard_width = 27; // Approximation
        let start_x = area.x + (area.width.saturating_sub(keyboard_width)) / 2;
        let start_y = area.y + (area.height.saturating_sub(8)) / 2;
        
        // Dessiner chaque rangée
        for (row_idx, row) in rows.iter().enumerate() {
            let y = start_y + row_idx as u16 * 2;
            let mut x = start_x + row_idx as u16 * 2; // Décalage pour chaque rangée
            
            for &key in row {
                let style = self.get_key_style(key);
                
                // Dessiner la touche [X]
                if x + 2 < area.right() && y < area.bottom() {
                    buf.set_string(x, y, "[", Style::default());
                    buf.set_string(x + 1, y, &key.to_string(), style);
                    buf.set_string(x + 2, y, "]", Style::default());
                }
                
                x += 3;
            }
        }
        
        // Ajouter labels pour les rangées
        if start_y > area.y {
            buf.set_string(start_x, start_y - 1, "QWERTY Layout", 
                Style::default().fg(Color::Cyan));
        }
    }
}

impl KeyboardWidget {
    fn get_key_style(&self, key: char) -> Style {
        let base = Style::default();
        
        if Some(key) == self.highlight_key {
            base.fg(Color::Black)
                .bg(Color::Green)
                .add_modifier(Modifier::BOLD)
        } else if self.recent_errors.contains(&key) {
            base.fg(Color::Red)
                .add_modifier(Modifier::UNDERLINED)
        } else {
            base.fg(Color::White)
        }
    }
}
```

### 3. Créer la table de correspondance AZERTY→QWERTY
```rust
pub fn get_azerty_equivalent(qwerty_key: char) -> Option<char> {
    match qwerty_key {
        'q' => Some('a'),
        'a' => Some('q'),
        'w' => Some('z'),
        'z' => Some('w'),
        'm' => Some(';'),
        ';' => Some('m'),
        '.' => Some('.'),  // Même position
        ',' => Some(','),  // Même position
        _ => None,
    }
}
```

### 4. Intégrer dans le layout principal
```rust
// src/ui/layout.rs
use crate::ui::widgets::keyboard::KeyboardWidget;

pub fn render(frame: &mut Frame, app: &App) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Header
            Constraint::Min(5),      // Content
            Constraint::Length(10),  // Keyboard
            Constraint::Length(3),   // Footer
        ])
        .split(frame.size());
    
    // ... header et content ...
    
    // Clavier
    let keyboard = KeyboardWidget::new()
        .highlight(app.next_expected_key())
        .with_errors(app.recent_errors());
    
    let keyboard_block = Block::default()
        .title("Keyboard")
        .borders(Borders::ALL);
    
    let keyboard_area = keyboard_block.inner(main_layout[2]);
    frame.render_widget(keyboard_block, main_layout[2]);
    frame.render_widget(keyboard, keyboard_area);
    
    // ... footer ...
}
```

### 5. Ajouter l'interaction avec les touches
```rust
// Dans app.rs ou input.rs
pub fn handle_typing(&mut self, c: char) {
    if let Some(expected) = self.current_expected_char() {
        if c == expected {
            self.advance_cursor();
            self.clear_errors();
        } else {
            self.record_error(expected, c);
            self.add_recent_error(c);
        }
    }
}
```

## 🎓 Critères d'Acceptation

- [x] Le clavier QWERTY s'affiche en 4 rangées
- [x] La prochaine touche attendue est surlignée en vert
- [x] Les erreurs récentes apparaissent en rouge souligné
- [x] Le clavier est centré dans sa zone
- [x] Bordures et titre "Keyboard" visibles
- [x] Les touches sont lisibles même sur petit écran
- [x] Le widget se met à jour en temps réel

**✅ Itération validée le 10/02/2026**

## 📚 Ressources

- [Ratatui Custom Widgets](https://ratatui.rs/concepts/widgets/)
- [Buffer API](https://docs.rs/ratatui/latest/ratatui/buffer/struct.Buffer.html)
- [ANSI Escape Codes](https://en.wikipedia.org/wiki/ANSI_escape_code)

## 📝 Notes pour le Développeur

**Temps estimé:** 3-4 heures

**Défis techniques:**
- Le clavier doit rester lisible même avec une petite taille
- Considérer une version compacte pour les petits terminaux
- Gérer les caractères spéciaux (|, {, }, etc.)

**Améliorations futures:**
- Animation sur la touche attendue (clignotement)
- Historique des erreurs sur le clavier
- Souris : cliquer sur une touche pour info
- Mode compact pour petits écrans

**Test:**
```bash
cargo run
# Vérifier que le clavier s'affiche
# Redimensionner le terminal pour tester l'adaptation
```

**Prochaine étape:** Système de chargement des leçons depuis des fichiers.
