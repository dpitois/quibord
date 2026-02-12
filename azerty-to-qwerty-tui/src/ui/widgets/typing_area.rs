use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Widget,
};

use crate::config::ThemeColors;

pub struct TypingArea<'a> {
    target: &'a str,
    input: &'a str,
    theme: &'a ThemeColors,
}

impl<'a> TypingArea<'a> {
    pub fn new(target: &'a str, input: &'a str, theme: &'a ThemeColors) -> Self {
        Self {
            target,
            input,
            theme,
        }
    }
}

impl<'a> Widget for TypingArea<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut lines = Vec::new();
        let mut current_line = Vec::new();
        let mut x = 0u16;

        for (idx, target_char) in self.target.chars().enumerate() {
            let style = if idx < self.input.len() {
                let input_char = self.input.chars().nth(idx).unwrap();
                if input_char == target_char {
                    Style::default().fg(self.theme.success)
                } else {
                    Style::default()
                        .fg(self.theme.error)
                        .add_modifier(Modifier::UNDERLINED)
                }
            } else if idx == self.input.len() {
                Style::default()
                    .fg(self.theme.background)
                    .bg(self.theme.warning)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(self.theme.secondary)
            };

            current_line.push(Span::styled(target_char.to_string(), style));
            x += 1;

            if x >= area.width {
                lines.push(Line::from(current_line));
                current_line = Vec::new();
                x = 0;
            }
        }

        if !current_line.is_empty() {
            lines.push(Line::from(current_line));
        }

        for (idx, line) in lines.iter().enumerate() {
            if area.y + (idx as u16) < area.bottom() {
                buf.set_line(area.x, area.y + idx as u16, line, area.width);
            }
        }
    }
}
