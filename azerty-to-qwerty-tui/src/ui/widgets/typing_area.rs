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
}

impl<'a> TypingArea<'a> {
    pub fn new(target: &'a str, input: &'a str) -> Self {
        Self { target, input }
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
                    Style::default()
                        .fg(Color::Red)
                        .add_modifier(Modifier::UNDERLINED)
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
            if area.y + (idx as u16) < area.bottom() {
                buf.set_line(area.x, area.y + idx as u16, line, area.width);
            }
        }
    }
}
