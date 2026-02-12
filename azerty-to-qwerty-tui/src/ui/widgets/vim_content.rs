use crate::config::ThemeColors;
use crate::models::vim_state::VimMode;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    widgets::Widget,
};

pub struct VimContentWidget<'a> {
    content: &'a [String],
    cursor: (usize, usize),
    mode: VimMode,
    target: Option<(usize, usize)>,
    theme: &'a ThemeColors,
}

impl<'a> VimContentWidget<'a> {
    pub fn new(
        content: &'a [String],
        cursor: (usize, usize),
        mode: VimMode,
        theme: &'a ThemeColors,
    ) -> Self {
        Self {
            content,
            cursor,
            mode,
            target: None,
            theme,
        }
    }

    #[allow(dead_code)]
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

            let line_num = format!("{:3} ", line_idx + 1);
            buf.set_string(
                area.x,
                y,
                &line_num,
                Style::default().fg(self.theme.secondary),
            );

            let x_offset = area.x + 4;

            for (col_idx, ch) in line.chars().enumerate() {
                let x = x_offset + col_idx as u16;
                if x >= area.right() || x < x_offset {
                    continue;
                }

                let style = if (line_idx, col_idx) == self.cursor {
                    match self.mode {
                        VimMode::Normal => Style::default()
                            .bg(self.theme.foreground)
                            .fg(self.theme.background),
                        VimMode::Insert => Style::default()
                            .bg(self.theme.success)
                            .fg(self.theme.background),
                        VimMode::Visual => Style::default()
                            .bg(self.theme.accent)
                            .fg(self.theme.background),
                        VimMode::Command => Style::default()
                            .bg(self.theme.warning)
                            .fg(self.theme.background),
                        VimMode::Search => Style::default()
                            .bg(self.theme.highlight)
                            .fg(self.theme.background),
                    }
                } else if self.target == Some((line_idx, col_idx)) || ch == 'X' {
                    Style::default()
                        .fg(self.theme.success)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(self.theme.foreground)
                };

                buf.set_string(x, y, &ch.to_string(), style);
            }
        }
    }
}
