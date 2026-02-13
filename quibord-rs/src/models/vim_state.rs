use crate::models::{
    macro_recorder::MacroRecorder,
    search_state::SearchState,
    text_objects::{TextObject, TextObjectRange},
};
use crossterm::event::KeyEvent;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub enum VimMode {
    Normal,
    Insert,
    Visual,
    Command,
    Search,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum PendingAction {
    Motion(char),     // d, c, y waiting for motion
    TextObject(char), // d, c, y, v waiting for i/a + object
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct EditorState {
    pub content: Vec<String>,
    pub cursor: (usize, usize),
}

#[allow(dead_code)]
pub struct VimState {
    pub mode: VimMode,
    pub cursor_position: (usize, usize), // line, column
    pub command_buffer: String,
    pub last_command: Option<String>,
    pub visual_start: Option<(usize, usize)>,
    pub registers: HashMap<char, String>,
    pub undo_stack: Vec<EditorState>,
    pub redo_stack: Vec<EditorState>,
    pub clipboard: String,                         // Default register
    pub pending_command: Option<char>,             // For commands waiting for motion (d, c, y)
    pub pending_text_object: Option<(char, char)>, // For text objects: (operator, i/a)
    pub search_state: SearchState,
    pub macro_recorder: MacroRecorder,
    pub macro_playback: Option<Vec<KeyEvent>>, // Keys being played back
    pub macro_playback_idx: usize,             // Current position in playback
}

#[allow(dead_code)]
impl VimState {
    pub fn new() -> Self {
        Self {
            mode: VimMode::Normal,
            cursor_position: (0, 0),
            command_buffer: String::new(),
            last_command: None,
            visual_start: None,
            registers: HashMap::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: String::new(),
            pending_command: None,
            pending_text_object: None,
            search_state: SearchState::new(),
            macro_recorder: MacroRecorder::new(),
            macro_playback: None,
            macro_playback_idx: 0,
        }
    }

    pub fn save_undo_state(&mut self, content: &[String]) {
        self.undo_stack.push(EditorState {
            content: content.to_vec(),
            cursor: self.cursor_position,
        });
        // Limit history size
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
        // Clear redo stack on new action
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current_content: &[String]) -> Option<EditorState> {
        if let Some(state) = self.undo_stack.pop() {
            // Save current state to redo stack
            self.redo_stack.push(EditorState {
                content: current_content.to_vec(),
                cursor: self.cursor_position,
            });
            self.cursor_position = state.cursor;
            Some(state)
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<EditorState> {
        self.redo_stack.pop()
    }

    pub fn has_pending_command(&self) -> bool {
        self.pending_command.is_some()
    }

    pub fn set_pending_command(&mut self, cmd: char) {
        self.pending_command = Some(cmd);
    }

    pub fn clear_pending_command(&mut self) {
        self.pending_command = None;
    }

    pub fn get_pending_command(&self) -> Option<char> {
        self.pending_command
    }

    pub fn set_pending_text_object(&mut self, operator: char, inner_or_around: char) {
        self.pending_text_object = Some((operator, inner_or_around));
    }

    pub fn clear_pending_text_object(&mut self) {
        self.pending_text_object = None;
    }

    pub fn has_pending_text_object(&self) -> bool {
        self.pending_text_object.is_some()
    }

    pub fn handle_text_object(
        &mut self,
        operator: char,
        inner_or_around: char,
        obj_char: char,
        content: &mut [String],
    ) -> bool {
        if let Some(obj) = TextObject::from_chars(inner_or_around, obj_char) {
            if let Some(range) =
                TextObjectRange::find(content, self.cursor_position.0, self.cursor_position.1, obj)
            {
                self.save_undo_state(content);

                match operator {
                    'c' => {
                        self.delete_range(&range, content);
                        self.cursor_position = (range.start_line, range.start_col);
                        self.enter_insert_mode();
                        true
                    }
                    'd' => {
                        self.delete_range(&range, content);
                        self.cursor_position = (range.start_line, range.start_col);
                        true
                    }
                    'y' => {
                        self.yank_range(&range, content);
                        true
                    }
                    'v' => {
                        self.enter_visual_mode();
                        self.visual_start = Some((range.start_line, range.start_col));
                        self.cursor_position = (range.end_line, range.end_col);
                        true
                    }
                    _ => false,
                }
            } else {
                false
            }
        } else {
            false
        }
    }

    fn delete_range(&mut self, range: &TextObjectRange, content: &mut [String]) {
        if range.start_line == range.end_line {
            // Same line
            let line = &mut content[range.start_line];
            if range.start_col < line.len() && range.end_col <= line.len() {
                self.clipboard = line.drain(range.start_col..range.end_col).collect();
            }
        } else {
            // Multi-lines (simplified)
            let mut extracted = String::new();

            #[allow(clippy::needless_range_loop)]
            for line_idx in range.start_line..=range.end_line {
                let line = &content[line_idx];
                let start = if line_idx == range.start_line {
                    range.start_col
                } else {
                    0
                };
                let end = if line_idx == range.end_line {
                    range.end_col
                } else {
                    line.len()
                };

                if start < line.len() && end <= line.len() {
                    extracted.push_str(&line[start..end]);
                }
                if line_idx != range.end_line {
                    extracted.push('\n');
                }
            }

            self.clipboard = extracted;

            // Simplification: only delete on the first line for now
            let line = &mut content[range.start_line];
            if range.start_col < line.len() {
                line.drain(range.start_col..line.len());
            }
        }
    }

    fn yank_range(&mut self, range: &TextObjectRange, content: &[String]) {
        let mut extracted = String::new();

        #[allow(clippy::needless_range_loop)]
        for line_idx in range.start_line..=range.end_line {
            let line = &content[line_idx];
            let start = if line_idx == range.start_line {
                range.start_col
            } else {
                0
            };
            let end = if line_idx == range.end_line {
                range.end_col
            } else {
                line.len()
            };

            if start < line.len() && end <= line.len() {
                extracted.push_str(&line[start..end]);
            }
            if line_idx != range.end_line {
                extracted.push('\n');
            }
        }

        self.clipboard = extracted;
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

    pub fn enter_search_mode(&mut self) {
        self.mode = VimMode::Search;
        self.search_state.start_search();
    }

    pub fn exit_search_mode(&mut self) {
        self.mode = VimMode::Normal;
    }

    pub fn is_playing_macro(&self) -> bool {
        self.macro_playback.is_some()
    }

    pub fn start_macro_playback(&mut self, register: char) {
        if let Some(keys) = self.macro_recorder.get_macro(register).cloned() {
            self.macro_playback = Some(keys);
            self.macro_playback_idx = 0;
        }
    }

    pub fn get_next_macro_key(&mut self) -> Option<KeyEvent> {
        if let Some(ref keys) = self.macro_playback {
            if self.macro_playback_idx < keys.len() {
                let key = keys[self.macro_playback_idx];
                self.macro_playback_idx += 1;
                Some(key)
            } else {
                self.macro_playback = None;
                self.macro_playback_idx = 0;
                None
            }
        } else {
            None
        }
    }

    pub fn handle_search_input(&mut self, c: char, content: &mut [String]) -> bool {
        match c {
            '\x1b' => {
                // Escape - cancel search
                self.search_state.cancel_search();
                self.exit_search_mode();
                false
            }
            '\n' | '\r' => {
                // Enter - execute search
                self.search_state.execute_search(content);
                self.exit_search_mode();
                // Jump to first match if found
                if let Some((line, col)) = self.search_state.get_current_match() {
                    self.cursor_position = (line, col);
                }
                true
            }
            '\x08' | '\x7f' => {
                // Backspace
                self.search_state.remove_last_char();
                false
            }
            _ => {
                self.search_state.add_char(c);
                false
            }
        }
    }

    pub fn start_macro_recording(&mut self, register: char) {
        self.macro_recorder.start_recording(register);
    }

    pub fn stop_macro_recording(&mut self) {
        self.macro_recorder.stop_recording();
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
            line = line.saturating_sub(delta_line.unsigned_abs());
        } else {
            line = (line + delta_line as usize).min(max_lines.saturating_sub(1));
        }

        if delta_col < 0 {
            col = col.saturating_sub(delta_col.unsigned_abs());
        } else {
            col = (col + delta_col as usize).min(line_len.saturating_sub(1));
        }

        self.cursor_position = (line, col);
    }

    pub fn handle_normal_command(&mut self, c: char, content: &mut Vec<String>) {
        // Handle pending text object (operator + i/a waiting for object type)
        if let Some((operator, inner_or_around)) = self.pending_text_object {
            self.clear_pending_text_object();
            self.handle_text_object(operator, inner_or_around, c, content);
            return;
        }

        // Handle pending command (d, c, y waiting for motion)
        if let Some(pending) = self.pending_command {
            self.handle_pending_command(pending, c, content);
            return;
        }

        match c {
            // Navigation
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

            // Insert modes
            'i' => self.enter_insert_mode(),
            'I' => {
                self.cursor_position.1 = 0;
                self.enter_insert_mode();
            }
            'a' => {
                self.move_cursor(0, 1, content.len(), content[self.cursor_position.0].len());
                self.enter_insert_mode();
            }
            'A' => {
                let line_len = content[self.cursor_position.0].len();
                self.cursor_position.1 = line_len;
                self.enter_insert_mode();
            }
            'o' => {
                self.save_undo_state(content);
                let line = self.cursor_position.0 + 1;
                content.insert(line, String::new());
                self.cursor_position = (line, 0);
                self.enter_insert_mode();
            }
            'O' => {
                self.save_undo_state(content);
                let line = self.cursor_position.0;
                content.insert(line, String::new());
                self.cursor_position = (line, 0);
                self.enter_insert_mode();
            }

            // Word motions
            'w' => self.move_to_next_word(content),
            'b' => self.move_to_prev_word(content),
            'e' => self.move_to_end_of_word(content),

            // Line navigation
            '0' => self.cursor_position.1 = 0,
            '$' => self.cursor_position.1 = content[self.cursor_position.0].len().saturating_sub(1),
            'g' => self.command_buffer.push('g'), // Wait for second 'g'
            'G' => self.cursor_position.0 = content.len().saturating_sub(1),

            // Mode switching
            ':' => self.mode = VimMode::Command,
            'v' => {
                // 'v' without text object enters visual mode
                if !self.has_pending_text_object() {
                    self.enter_visual_mode();
                }
            }
            'V' => {
                // Line-wise visual mode - enter visual and select current line
                self.enter_visual_mode();
                let line = self.cursor_position.0;
                self.visual_start = Some((line, 0));
            }

            // Deletion
            'x' => {
                self.save_undo_state(content);
                self.delete_char(content);
            }
            'd' => self.set_pending_command('d'),
            'D' => {
                self.save_undo_state(content);
                self.delete_to_end_of_line(content);
            }

            // Change
            'r' => self.set_pending_command('r'),
            'c' => self.set_pending_command('c'),
            'C' => {
                self.save_undo_state(content);
                self.delete_to_end_of_line(content);
                self.enter_insert_mode();
            }

            // Yank and Paste
            'y' => self.set_pending_command('y'),
            'p' => self.paste_after(content),
            'P' => self.paste_before(content),

            // Undo/Redo
            'u' => {} // Handled in vim_lesson_mode

            // Search
            '/' => self.enter_search_mode(),
            'n' => {
                if let Some((line, col)) = self.search_state.next_match() {
                    self.cursor_position = (line, col);
                }
            }
            'N' => {
                if let Some((line, col)) = self.search_state.prev_match() {
                    self.cursor_position = (line, col);
                }
            }

            // Macro recording - handled in vim_lesson_mode to record keys
            'q' => {} // Handled in vim_lesson_mode

            // Macro playback - handled in vim_lesson_mode
            '@' => {} // Handled in vim_lesson_mode

            _ => {}
        }
    }

    fn handle_pending_command(&mut self, pending: char, motion: char, content: &mut Vec<String>) {
        // Check if this is a text object prefix (i or a)
        if motion == 'i' || motion == 'a' {
            self.pending_text_object = Some((pending, motion));
            self.clear_pending_command();
            return;
        }

        self.clear_pending_command();

        match pending {
            'd' => {
                self.save_undo_state(content);
                match motion {
                    'd' => self.delete_line(content),
                    'w' => self.delete_word(content),
                    '$' => self.delete_to_end_of_line(content),
                    '0' => self.delete_to_start_of_line(content),
                    _ => {}
                }
            }
            'c' => {
                self.save_undo_state(content);
                match motion {
                    'w' => {
                        self.delete_word(content);
                        self.enter_insert_mode();
                    }
                    'c' => {
                        self.change_line(content);
                        self.enter_insert_mode();
                    }
                    _ => {}
                }
            }
            'y' => match motion {
                'y' => self.yank_line(content),
                'w' => self.yank_word(content),
                _ => {}
            },
            'r' => {
                self.save_undo_state(content);
                self.replace_char(content, motion);
            }
            'v' => {
                // Handle visual mode with text objects
                // This is handled by the text object check above
            }
            _ => {}
        }
    }

    // Deletion operations
    fn delete_char(&mut self, content: &mut [String]) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &mut content[line];
            if col < line_content.len() {
                line_content.remove(col);
            }
        }
    }

    fn delete_line(&mut self, content: &mut Vec<String>) {
        let line = self.cursor_position.0;
        if line < content.len() {
            self.clipboard = content.remove(line);
            if content.is_empty() {
                content.push(String::new());
            }
            if line >= content.len() {
                self.cursor_position.0 = content.len().saturating_sub(1);
            }
        }
    }

    fn delete_word(&mut self, content: &mut [String]) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &mut content[line];
            if col < line_content.len() {
                if let Some(end) = line_content[col..].find(' ') {
                    self.clipboard = line_content.drain(col..col + end).collect();
                } else {
                    self.clipboard = line_content.split_off(col);
                }
            }
        }
    }

    fn delete_to_end_of_line(&mut self, content: &mut [String]) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &mut content[line];
            if col < line_content.len() {
                self.clipboard = line_content.split_off(col);
            }
        }
    }

    fn delete_to_start_of_line(&mut self, content: &mut [String]) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &mut content[line];
            if col > 0 && col <= line_content.len() {
                self.clipboard = line_content.drain(0..col).collect();
                self.cursor_position.1 = 0;
            }
        }
    }

    // Change operations
    fn change_line(&mut self, content: &mut [String]) {
        let line = self.cursor_position.0;
        if line < content.len() {
            self.clipboard = std::mem::take(&mut content[line]);
            self.cursor_position.1 = 0;
        }
    }

    fn replace_char(&mut self, content: &mut [String], c: char) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &mut content[line];
            if col < line_content.len() {
                line_content.replace_range(col..col + 1, &c.to_string());
            }
        }
    }

    // Yank operations
    fn yank_line(&mut self, content: &[String]) {
        let line = self.cursor_position.0;
        if line < content.len() {
            self.clipboard = content[line].clone();
        }
    }

    fn yank_word(&mut self, content: &[String]) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &content[line];
            if col < line_content.len() {
                if let Some(end) = line_content[col..].find(' ') {
                    self.clipboard = line_content[col..col + end].to_string();
                } else {
                    self.clipboard = line_content[col..].to_string();
                }
            }
        }
    }

    // Paste operations
    fn paste_after(&mut self, content: &mut [String]) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &mut content[line];
            if col < line_content.len() {
                line_content.insert_str(col + 1, &self.clipboard);
            } else {
                line_content.push_str(&self.clipboard);
            }
        }
    }

    fn paste_before(&mut self, content: &mut [String]) {
        let (line, col) = self.cursor_position;
        if line < content.len() {
            let line_content = &mut content[line];
            line_content.insert_str(col, &self.clipboard);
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
