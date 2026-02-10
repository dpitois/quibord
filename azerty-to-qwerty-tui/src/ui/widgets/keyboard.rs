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

impl Widget for KeyboardWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Définir les 4 rangées du clavier QWERTY
        let row1: &[char] = &['`', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='];
        let row2: &[char] = &['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', '[', ']', '\\'];
        let row3: &[char] = &['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';', '\''];
        let row4: &[char] = &['z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '/'];
        
        let rows: Vec<&[char]> = vec![row1, row2, row3, row4];
        
        // Centrer le clavier dans la zone
        let keyboard_width = 27; // Approximation
        let start_x = area.x + (area.width.saturating_sub(keyboard_width)) / 2;
        let start_y = area.y + (area.height.saturating_sub(8)) / 2;
        
        // Dessiner chaque rangée
        for (row_idx, row) in rows.iter().enumerate() {
            let y = start_y + row_idx as u16 * 2;
            let mut x = start_x + row_idx as u16 * 2; // Décalage pour chaque rangée
            
            for &key in *row {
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
        
        // Afficher l'overlay AZERTY si demandé
        if self.show_azerty_overlay {
            // TODO: Implement AZERTY overlay display
        }
    }
}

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
