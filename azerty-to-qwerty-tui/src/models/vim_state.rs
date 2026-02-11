use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub enum VimMode {
    Normal,
    Insert,
    Visual,
    Command,
}

pub struct VimState {
    pub mode: VimMode,
    pub cursor_position: (usize, usize), // line, column
    pub command_buffer: String,
    pub last_command: Option<String>,
    pub visual_start: Option<(usize, usize)>,
}

impl VimState {
    pub fn new() -> Self {
        Self {
            mode: VimMode::Normal,
            cursor_position: (0, 0),
            command_buffer: String::new(),
            last_command: None,
            visual_start: None,
        }
    }

    pub fn enter_normal_mode(&mut self) {
        self.mode = VimMode::Normal;
    }

    pub fn enter_insert_mode(&mut self) {
        self.mode = VimMode::Insert;
    }

    pub fn enter_visual_mode(&mut self) {
        self.mode = VimMode::Visual;
        self.visual_start = Some(self.cursor_position);
    }

    pub fn move_cursor(
        &mut self,
        delta_line: isize,
        delta_col: isize,
        max_lines: usize,
        line_len: usize,
    ) {
        let (mut line, mut col) = self.cursor_position;

        // Appliquer le delta
        if delta_line < 0 {
            line = line.saturating_sub(delta_line.abs() as usize);
        } else {
            line = (line + delta_line as usize).min(max_lines.saturating_sub(1));
        }

        if delta_col < 0 {
            col = col.saturating_sub(delta_col.abs() as usize);
        } else {
            col = (col + delta_col as usize).min(line_len.saturating_sub(1));
        }

        self.cursor_position = (line, col);
    }

    pub fn handle_normal_command(&mut self, c: char, content: &mut Vec<String>) {
        match c {
            'h' => self.move_cursor(0, -1, content.len(), content[self.cursor_position.0].len()),
            'j' => {
                let max_lines = content.len();
                let next_line_len = if self.cursor_position.0 + 1 < content.len() {
                    content[self.cursor_position.0 + 1].len()
                } else {
                    0
                };
                self.move_cursor(1, 0, max_lines, next_line_len);
            }
            'k' => {
                let prev_line_len = if self.cursor_position.0 > 0 {
                    content[self.cursor_position.0 - 1].len()
                } else {
                    0
                };
                self.move_cursor(-1, 0, content.len(), prev_line_len);
            }
            'l' => self.move_cursor(0, 1, content.len(), content[self.cursor_position.0].len()),
            'i' => self.enter_insert_mode(),
            'a' => {
                self.move_cursor(0, 1, content.len(), content[self.cursor_position.0].len());
                self.enter_insert_mode();
            }
            'w' => self.move_to_next_word(content),
            'b' => self.move_to_prev_word(content),
            'e' => self.move_to_end_of_word(content),
            '0' => self.cursor_position.1 = 0,
            '$' => self.cursor_position.1 = content[self.cursor_position.0].len().saturating_sub(1),
            'g' => self.command_buffer.push('g'), // Wait for second 'g'
            'G' => self.cursor_position.0 = content.len().saturating_sub(1),
            ':' => self.mode = VimMode::Command,
            'v' => self.enter_visual_mode(),
            _ => {}
        }
    }

    fn move_to_next_word(&mut self, content: &[String]) {
        // Simplifié: avancer d'un mot
        let line = &content[self.cursor_position.0];
        let col = self.cursor_position.1;

        if let Some(pos) = line[col..].find(' ') {
            self.cursor_position.1 = col + pos + 1;
        }
    }

    fn move_to_prev_word(&mut self, content: &[String]) {
        // Simplifié: reculer d'un mot
        let line = &content[self.cursor_position.0];
        let col = self.cursor_position.1;

        if col > 0 {
            if let Some(pos) = line[..col].rfind(' ') {
                self.cursor_position.1 = pos + 1;
            } else {
                self.cursor_position.1 = 0;
            }
        }
    }

    fn move_to_end_of_word(&mut self, content: &[String]) {
        // Simplifié: fin du mot courant
        let line = &content[self.cursor_position.0];
        let col = self.cursor_position.1;

        if let Some(pos) = line[col..].find(' ') {
            self.cursor_position.1 = col + pos.saturating_sub(1);
        } else {
            self.cursor_position.1 = line.len().saturating_sub(1);
        }
    }
}

impl Default for VimState {
    fn default() -> Self {
        Self::new()
    }
}
