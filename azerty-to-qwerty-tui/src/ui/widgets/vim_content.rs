use crate::models::vim_state::VimMode;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};

pub struct VimContentWidget<'a> {
    content: &'a [String],
    cursor: (usize, usize),
    mode: VimMode,
    target: Option<(usize, usize)>,
}

impl<'a> VimContentWidget<'a> {
    pub fn new(content: &'a [String], cursor: (usize, usize), mode: VimMode) -> Self {
        Self {
            content,
            cursor,
            mode,
            target: None,
        }
    }

    pub fn with_target(mut self, target: (usize, usize)) -> Self {
        self.target = Some(target);
        self
    }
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
                        VimMode::Search => Style::default().bg(Color::Magenta).fg(Color::White),
                    }
                } else if self.target == Some((line_idx, col_idx)) || ch == 'X' {
                    // Cible
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                buf.set_string(x, y, &ch.to_string(), style);
            }
        }
    }
}
