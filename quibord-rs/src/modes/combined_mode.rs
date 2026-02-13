use crate::models::{
    vim_state::{VimMode, VimState},
    Lesson,
};
use std::time::Instant;

pub struct CombinedMode {
    pub lesson: Lesson,
    pub current_exercise_idx: usize,
    pub vim_state: VimState,
    pub content: Vec<String>,
    pub target_content: Vec<String>,
    pub optimal_keystrokes: u32,
    pub current_keystrokes: u32,
    pub completed: bool,
    pub start_time: Option<Instant>,
    pub last_command: Option<String>,
    pub strict_mode: bool,
}

#[derive(Debug, PartialEq)]
pub enum CombinedAction {
    Continue,
    ExerciseComplete,
    LessonComplete,
    BackToMenu,
    CheatDetected,
}

impl CombinedMode {
    pub fn new(lesson: Lesson) -> Self {
        Self::with_strict_mode(lesson, false)
    }

    pub fn with_strict_mode(lesson: Lesson, strict_mode: bool) -> Self {
        let exercise = &lesson.exercises[0];
        let content = Self::parse_content(&exercise.content);
        let target_content = Self::parse_content(exercise.expected_final_content.as_deref().unwrap_or(""));
        let optimal_keystrokes = exercise.optimal_keystrokes.unwrap_or(0);

        Self {
            lesson,
            current_exercise_idx: 0,
            vim_state: VimState::new(),
            content,
            target_content,
            optimal_keystrokes,
            current_keystrokes: 0,
            completed: false,
            start_time: None,
            last_command: None,
            strict_mode,
        }
    }

    fn parse_content(content: &str) -> Vec<String> {
        if content.is_empty() {
            vec![String::new()]
        } else {
            content.lines().map(|s| s.to_string()).collect()
        }
    }

    pub fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> CombinedAction {
        use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers};

        if key.kind != KeyEventKind::Press {
            return CombinedAction::Continue;
        }

        // Check for strict mode violations (arrow keys)
        if self.strict_mode {
            match key.code {
                KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right |
                KeyCode::PageUp | KeyCode::PageDown | KeyCode::Home | KeyCode::End => {
                    return CombinedAction::CheatDetected;
                }
                _ => {}
            }
        }

        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }

        match key.code {
            KeyCode::Char(c) => {
                if key.modifiers.contains(KeyModifiers::CONTROL) && c == 'r' {
                    // Redo (not implemented in CombinedMode yet, but could be)
                    return CombinedAction::Continue;
                }
                if c == 'u' && self.vim_state.mode == VimMode::Normal {
                    // Undo
                    if let Some(state) = self.vim_state.undo(&self.content) {
                        self.content = state.content;
                        self.vim_state.cursor_position = state.cursor;
                    }
                    return CombinedAction::Continue;
                }
                
                self.current_keystrokes += 1;
                self.handle_char(c)
            }
            KeyCode::Esc => {
                match self.vim_state.mode {
                    VimMode::Normal => CombinedAction::BackToMenu,
                    _ => {
                        self.vim_state.enter_normal_mode();
                        self.check_completion();
                        if self.completed {
                            CombinedAction::ExerciseComplete
                        } else {
                            CombinedAction::Continue
                        }
                    }
                }
            }
            KeyCode::Enter => {
                if self.vim_state.mode == VimMode::Command {
                    // Simplified command execution
                    let cmd = self.vim_state.command_buffer.clone();
                    self.vim_state.command_buffer.clear();
                    self.vim_state.enter_normal_mode();
                    
                    if cmd == "q" || cmd == "q!" {
                        return CombinedAction::BackToMenu;
                    }
                    
                    self.check_completion();
                    if self.completed {
                        CombinedAction::ExerciseComplete
                    } else {
                        CombinedAction::Continue
                    }
                } else if self.vim_state.mode == VimMode::Insert {
                    self.current_keystrokes += 1;
                    self.insert_char('\n');
                    self.check_completion();
                    if self.completed {
                        CombinedAction::ExerciseComplete
                    } else {
                        CombinedAction::Continue
                    }
                } else {
                    CombinedAction::Continue
                }
            }
            KeyCode::Backspace => {
                if self.vim_state.mode == VimMode::Insert {
                    self.current_keystrokes += 1;
                    self.handle_backspace();
                    self.check_completion();
                    if self.completed {
                        CombinedAction::ExerciseComplete
                    } else {
                        CombinedAction::Continue
                    }
                } else if self.vim_state.mode == VimMode::Command {
                    self.vim_state.command_buffer.pop();
                    CombinedAction::Continue
                } else {
                    CombinedAction::Continue
                }
            }
            _ => CombinedAction::Continue,
        }
    }

    fn handle_char(&mut self, c: char) -> CombinedAction {
        match self.vim_state.mode {
            VimMode::Normal => {
                self.vim_state.handle_normal_command(c, &mut self.content);
                self.last_command = Some(c.to_string());
                self.check_completion();
                if self.completed {
                    CombinedAction::ExerciseComplete
                } else {
                    CombinedAction::Continue
                }
            }
            VimMode::Insert => {
                self.insert_char(c);
                self.check_completion();
                if self.completed {
                    CombinedAction::ExerciseComplete
                } else {
                    CombinedAction::Continue
                }
            }
            VimMode::Command => {
                self.vim_state.command_buffer.push(c);
                CombinedAction::Continue
            }
            VimMode::Search => {
                if self.vim_state.handle_search_input(c, &mut self.content) {
                    self.check_completion();
                    if self.completed {
                        return CombinedAction::ExerciseComplete;
                    }
                }
                CombinedAction::Continue
            }
            VimMode::Visual => {
                // Visual mode not fully implemented in this minimal version
                // but we can enter/exit it via VimState
                CombinedAction::Continue
            }
        }
    }

    fn insert_char(&mut self, c: char) {
        let (row, col) = self.vim_state.cursor_position;
        if row < self.content.len() {
            if c == '\n' {
                let current_line = self.content[row].clone();
                let (left, right) = current_line.split_at(col);
                self.content[row] = left.to_string();
                self.content.insert(row + 1, right.to_string());
                self.vim_state.cursor_position = (row + 1, 0);
            } else {
                self.content[row].insert(col, c);
                self.vim_state.cursor_position = (row, col + 1);
            }
        }
    }

    fn handle_backspace(&mut self) {
        let (row, col) = self.vim_state.cursor_position;
        if col > 0 {
            self.content[row].remove(col - 1);
            self.vim_state.cursor_position = (row, col - 1);
        } else if row > 0 {
            let current_line = self.content.remove(row);
            let prev_line_len = self.content[row - 1].len();
            self.content[row - 1].push_str(&current_line);
            self.vim_state.cursor_position = (row - 1, prev_line_len);
        }
    }

    fn check_completion(&mut self) {
        if self.content == self.target_content {
            self.completed = true;
        }
    }

    pub fn next_exercise(&mut self) -> CombinedAction {
        self.current_exercise_idx += 1;
        if self.current_exercise_idx < self.lesson.exercises.len() {
            self.reset_current_exercise();
            CombinedAction::Continue
        } else {
            CombinedAction::LessonComplete
        }
    }

    pub fn reset_current_exercise(&mut self) {
        let exercise = &self.lesson.exercises[self.current_exercise_idx];
        self.content = Self::parse_content(&exercise.content);
        self.target_content = Self::parse_content(exercise.expected_final_content.as_deref().unwrap_or(""));
        self.optimal_keystrokes = exercise.optimal_keystrokes.unwrap_or(0);
        self.current_keystrokes = 0;
        self.completed = false;
        self.vim_state = VimState::new();
        self.last_command = None;
    }

    pub fn efficiency_score(&self) -> u32 {
        if self.optimal_keystrokes == 0 {
            return 100;
        }
        if self.current_keystrokes == 0 {
            return 0;
        }
        let score = (self.optimal_keystrokes as f32 / self.current_keystrokes as f32 * 100.0) as u32;
        score.min(100)
    }
}
