use crate::config::ThemeColors;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    widgets::Widget,
};

use std::collections::HashMap;

pub struct KeyboardWidget<'a> {
    highlight_key: Option<char>,
    recent_errors: Vec<char>,
    error_map: Option<&'a HashMap<char, f64>>,
    show_azerty_overlay: bool,
    theme: Option<&'a ThemeColors>,
}

struct KeyDef {
    label: String,
    code: Option<char>,
    width: u16,
}

impl<'a> KeyboardWidget<'a> {
    pub fn new() -> Self {
        Self {
            highlight_key: None,
            recent_errors: Vec::new(),
            error_map: None,
            show_azerty_overlay: false,
            theme: None,
        }
    }

    pub fn highlight(mut self, key: char) -> Self {
        self.highlight_key = Some(key.to_ascii_lowercase());
        self
    }

    pub fn with_errors(mut self, errors: Vec<char>) -> Self {
        self.recent_errors = errors.into_iter().map(|c| c.to_ascii_lowercase()).collect();
        self
    }

    pub fn with_heatmap(mut self, error_map: &'a HashMap<char, f64>) -> Self {
        self.error_map = Some(error_map);
        self
    }

    #[allow(dead_code)]
    pub fn show_azerty(mut self, show: bool) -> Self {
        self.show_azerty_overlay = show;
        self
    }

    pub fn theme_colors(mut self, theme: &'a ThemeColors) -> Self {
        self.theme = Some(theme);
        self
    }

    fn get_key_style(&self, code: Option<char>) -> Style {
        let base = Style::default();
        let code = code.map(|c| c.to_ascii_lowercase());

        // Heatmap mode priority
        if let (Some(code), Some(error_map), Some(theme)) = (code, self.error_map, self.theme) {
            if let Some(&error_rate) = error_map.get(&code) {
                // Color gradient based on error rate
                let color = if error_rate > 0.20 {
                    theme.error // High error rate
                } else if error_rate > 0.05 {
                    theme.warning // Medium error rate
                } else {
                    theme.success // Low error rate
                };
                return base.bg(color).fg(theme.background).add_modifier(Modifier::BOLD);
            }
        }

        if let Some(theme) = self.theme {
            if code.is_some() && code == self.highlight_key {
                base.fg(theme.background)
                    .bg(theme.success)
                    .add_modifier(Modifier::BOLD)
            } else if code.is_some() && self.recent_errors.contains(&code.unwrap()) {
                base.fg(theme.error).add_modifier(Modifier::BOLD)
            } else {
                base.fg(theme.foreground)
            }
        } else if code.is_some() && code == self.highlight_key {
            base.fg(ratatui::style::Color::Black)
                .bg(ratatui::style::Color::Green)
                .add_modifier(Modifier::BOLD)
        } else if code.is_some() && self.recent_errors.contains(&code.unwrap()) {
            base.fg(ratatui::style::Color::Red)
                .add_modifier(Modifier::BOLD)
        } else {
            base.fg(ratatui::style::Color::White)
        }
    }

    fn draw_key(
        &self,
        buf: &mut Buffer,
        x: u16,
        y: u16,
        key: &KeyDef,
        theme: Option<&ThemeColors>,
    ) {
        let style = self.get_key_style(key.code);
        let border_style = if let Some(t) = theme {
            Style::default().fg(t.secondary)
        } else {
            Style::default().fg(ratatui::style::Color::DarkGray)
        };

        // Top border
        buf.set_string(x, y, "┌", border_style);
        buf.set_string(x + 1, y, "─".repeat((key.width - 2) as usize), border_style);
        buf.set_string(x + key.width - 1, y, "┐", border_style);

        // Content
        buf.set_string(x, y + 1, "│", border_style);
        let label_x = x + (key.width - key.label.len() as u16) / 2;
        buf.set_string(label_x, y + 1, &key.label, style);
        buf.set_string(x + key.width - 1, y + 1, "│", border_style);

        // AZERTY Overlay
        if self.show_azerty_overlay && key.code.is_some() && key.code != Some(' ') {
            buf.set_string(x, y + 2, "│", border_style);
            if let Some(code) = key.code {
                if let Some(azerty) = get_azerty_equivalent(code) {
                    let az_label = format!("({})", azerty.to_uppercase());
                    let az_style = if let Some(t) = theme {
                        Style::default().fg(t.secondary).add_modifier(Modifier::ITALIC)
                    } else {
                        Style::default()
                            .fg(ratatui::style::Color::DarkGray)
                            .add_modifier(Modifier::ITALIC)
                    };
                    let az_x = x + (key.width - az_label.len() as u16) / 2;
                    buf.set_string(az_x, y + 2, az_label, az_style);
                }
            }
            buf.set_string(x + key.width - 1, y + 2, "│", border_style);

            // Bottom border
            buf.set_string(x, y + 3, "└", border_style);
            buf.set_string(x + 1, y + 3, "─".repeat((key.width - 2) as usize), border_style);
            buf.set_string(x + key.width - 1, y + 3, "┘", border_style);
        } else {
            // Bottom border
            buf.set_string(x, y + 2, "└", border_style);
            buf.set_string(x + 1, y + 2, "─".repeat((key.width - 2) as usize), border_style);
            buf.set_string(x + key.width - 1, y + 2, "┘", border_style);
        }
    }
}

impl Widget for KeyboardWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let row0 = [
            KeyDef { label: "`".into(), code: Some('`'), width: 5 },
            KeyDef { label: "1".into(), code: Some('1'), width: 5 },
            KeyDef { label: "2".into(), code: Some('2'), width: 5 },
            KeyDef { label: "3".into(), code: Some('3'), width: 5 },
            KeyDef { label: "4".into(), code: Some('4'), width: 5 },
            KeyDef { label: "5".into(), code: Some('5'), width: 5 },
            KeyDef { label: "6".into(), code: Some('6'), width: 5 },
            KeyDef { label: "7".into(), code: Some('7'), width: 5 },
            KeyDef { label: "8".into(), code: Some('8'), width: 5 },
            KeyDef { label: "9".into(), code: Some('9'), width: 5 },
            KeyDef { label: "0".into(), code: Some('0'), width: 5 },
            KeyDef { label: "-".into(), code: Some('-'), width: 5 },
            KeyDef { label: "=".into(), code: Some('='), width: 5 },
            KeyDef { label: "Bksp".into(), code: None, width: 9 },
        ];
        
        let row1 = [
            KeyDef { label: "Tab".into(), code: None, width: 8 },
            KeyDef { label: "Q".into(), code: Some('q'), width: 5 },
            KeyDef { label: "W".into(), code: Some('w'), width: 5 },
            KeyDef { label: "E".into(), code: Some('e'), width: 5 },
            KeyDef { label: "R".into(), code: Some('r'), width: 5 },
            KeyDef { label: "T".into(), code: Some('t'), width: 5 },
            KeyDef { label: "Y".into(), code: Some('y'), width: 5 },
            KeyDef { label: "U".into(), code: Some('u'), width: 5 },
            KeyDef { label: "I".into(), code: Some('i'), width: 5 },
            KeyDef { label: "O".into(), code: Some('o'), width: 5 },
            KeyDef { label: "P".into(), code: Some('p'), width: 5 },
            KeyDef { label: "[".into(), code: Some('['), width: 5 },
            KeyDef { label: "]".into(), code: Some(']'), width: 5 },
            KeyDef { label: "\\".into(), code: Some('\\'), width: 6 },
        ];

        let row2 = [
            KeyDef { label: "Caps".into(), code: None, width: 10 },
            KeyDef { label: "A".into(), code: Some('a'), width: 5 },
            KeyDef { label: "S".into(), code: Some('s'), width: 5 },
            KeyDef { label: "D".into(), code: Some('d'), width: 5 },
            KeyDef { label: "F".into(), code: Some('f'), width: 5 },
            KeyDef { label: "G".into(), code: Some('g'), width: 5 },
            KeyDef { label: "H".into(), code: Some('h'), width: 5 },
            KeyDef { label: "J".into(), code: Some('j'), width: 5 },
            KeyDef { label: "K".into(), code: Some('k'), width: 5 },
            KeyDef { label: "L".into(), code: Some('l'), width: 5 },
            KeyDef { label: ";".into(), code: Some(';'), width: 5 },
            KeyDef { label: "'".into(), code: Some('\''), width: 5 },
            KeyDef { label: "Enter".into(), code: None, width: 9 },
        ];

        let row3 = [
            KeyDef { label: "Shift".into(), code: None, width: 13 },
            KeyDef { label: "Z".into(), code: Some('z'), width: 5 },
            KeyDef { label: "X".into(), code: Some('x'), width: 5 },
            KeyDef { label: "C".into(), code: Some('c'), width: 5 },
            KeyDef { label: "V".into(), code: Some('v'), width: 5 },
            KeyDef { label: "B".into(), code: Some('b'), width: 5 },
            KeyDef { label: "N".into(), code: Some('n'), width: 5 },
            KeyDef { label: "M".into(), code: Some('m'), width: 5 },
            KeyDef { label: ",".into(), code: Some(','), width: 5 },
            KeyDef { label: ".".into(), code: Some('.'), width: 5 },
            KeyDef { label: "/".into(), code: Some('/'), width: 5 },
            KeyDef { label: "Shift".into(), code: None, width: 11 },
        ];

        let row4 = [
            KeyDef { label: "".into(), code: None, width: 22 }, // Spacer
            KeyDef { label: "Space".into(), code: Some(' '), width: 30 },
            KeyDef { label: "".into(), code: None, width: 22 }, // Spacer
        ];

        let rows: [&[KeyDef]; 5] = [&row0, &row1, &row2, &row3, &row4];
        let current_key_height = if self.show_azerty_overlay { 4 } else { 3 };
        let total_height = rows.len() as u16 * (current_key_height - 1) + 1;
        let total_width = 74; 
        
        let start_x = area.x + (area.width.saturating_sub(total_width)) / 2;
        let start_y = area.y + (area.height.saturating_sub(total_height)) / 2;

        for (row_idx, row) in rows.iter().enumerate() {
            let y = start_y + row_idx as u16 * (current_key_height - 1);
            let mut x = start_x;

            for key in *row {
                if x + key.width <= area.right() 
                    && y + current_key_height <= area.bottom()
                    && (!key.label.is_empty() || key.code.is_some())
                {
                    self.draw_key(buf, x, y, key, self.theme);
                }
                x += key.width - 1; // Overlap borders
            }
        }
    }
}

pub fn get_azerty_equivalent(qwerty_key: char) -> Option<char> {
    match qwerty_key.to_ascii_lowercase() {
        'q' => Some('a'),
        'a' => Some('q'),
        'w' => Some('z'),
        'z' => Some('w'),
        'm' => Some(';'),
        ';' => Some('m'),
        _ => None,
    }
}
