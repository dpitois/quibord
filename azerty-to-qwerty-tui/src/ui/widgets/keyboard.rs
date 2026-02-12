use crate::config::ThemeColors;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    widgets::Widget,
};

pub struct KeyboardWidget<'a> {
    highlight_key: Option<char>,
    recent_errors: Vec<char>,
    show_azerty_overlay: bool,
    theme: Option<&'a ThemeColors>,
}

impl<'a> KeyboardWidget<'a> {
    pub fn new() -> Self {
        Self {
            highlight_key: None,
            recent_errors: Vec::new(),
            show_azerty_overlay: false,
            theme: None,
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

    pub fn theme_colors(mut self, theme: &'a ThemeColors) -> Self {
        self.theme = Some(theme);
        self
    }

    fn get_key_style(&self, key: char) -> Style {
        let base = Style::default();

        if let Some(theme) = self.theme {
            if Some(key) == self.highlight_key {
                base.fg(theme.background)
                    .bg(theme.success)
                    .add_modifier(Modifier::BOLD)
            } else if self.recent_errors.contains(&key) {
                base.fg(theme.error).add_modifier(Modifier::UNDERLINED)
            } else {
                base.fg(theme.foreground)
            }
        } else {
            if Some(key) == self.highlight_key {
                base.fg(ratatui::style::Color::Black)
                    .bg(ratatui::style::Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else if self.recent_errors.contains(&key) {
                base.fg(ratatui::style::Color::Red)
                    .add_modifier(Modifier::UNDERLINED)
            } else {
                base.fg(ratatui::style::Color::White)
            }
        }
    }
}

impl Widget for KeyboardWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let row1: &[char] = &[
            '`', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '=',
        ];
        let row2: &[char] = &[
            'q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', '[', ']', '\\',
        ];
        let row3: &[char] = &['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';', '\''];
        let row4: &[char] = &['z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '/'];

        let rows: Vec<&[char]> = vec![row1, row2, row3, row4];

        let keyboard_width = 27;
        let start_x = area.x + (area.width.saturating_sub(keyboard_width)) / 2;
        let start_y = area.y + (area.height.saturating_sub(8)) / 2;

        for (row_idx, row) in rows.iter().enumerate() {
            let y = start_y + row_idx as u16 * 2;
            let mut x = start_x + row_idx as u16 * 2;

            for &key in *row {
                let style = self.get_key_style(key);

                if x + 2 < area.right() && y < area.bottom() {
                    let bracket_style = if let Some(theme) = self.theme {
                        Style::default().fg(theme.secondary)
                    } else {
                        Style::default()
                    };
                    buf.set_string(x, y, "[", bracket_style);
                    buf.set_string(x + 1, y, &key.to_string(), style);
                    buf.set_string(x + 2, y, "]", bracket_style);
                }

                x += 3;
            }
        }

        if start_y > area.y {
            let label_style = if let Some(theme) = self.theme {
                Style::default().fg(theme.accent)
            } else {
                Style::default().fg(ratatui::style::Color::Cyan)
            };
            buf.set_string(start_x, start_y - 1, "QWERTY Layout", label_style);
        }

        if self.show_azerty_overlay {}
    }
}

#[allow(dead_code)]
pub fn get_azerty_equivalent(qwerty_key: char) -> Option<char> {
    match qwerty_key {
        'q' => Some('a'),
        'a' => Some('q'),
        'w' => Some('z'),
        'z' => Some('w'),
        'm' => Some(';'),
        ';' => Some('m'),
        '.' => Some('.'),
        ',' => Some(','),
        _ => None,
    }
}
