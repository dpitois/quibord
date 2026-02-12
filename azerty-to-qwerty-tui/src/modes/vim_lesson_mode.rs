use crate::models::{
    vim_state::{VimMode, VimState},
    Exercise, Lesson,
};
use std::time::Instant;

pub struct VimLessonMode {
    lesson: Lesson,
    current_exercise_idx: usize,
    vim_state: VimState,
    content: Vec<String>,
    target_position: Option<(usize, usize)>,
    completed: bool,
    start_time: Option<Instant>,
    commands_used: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub enum VimAction {
    Continue,
    ExerciseComplete,
    LessonComplete,
    BackToMenu,
}

impl VimLessonMode {
    pub fn new(lesson: Lesson) -> Self {
        let content = Self::parse_content(&lesson.exercises[0].content);
        let target = Self::parse_target(&lesson.exercises[0]);

        Self {
            lesson,
            current_exercise_idx: 0,
            vim_state: VimState::new(),
            content,
            target_position: target,
            completed: false,
            start_time: None,
            commands_used: Vec::new(),
        }
    }

    fn parse_content(content: &str) -> Vec<String> {
        content.lines().map(|s| s.to_string()).collect()
    }

    fn parse_target(exercise: &Exercise) -> Option<(usize, usize)> {
        // La cible sera déterminée par la recherche de 'X' dans le contenu
        // ou par des métadonnées spécifiques
        None
    }

    pub fn handle_input(&mut self, c: char) -> VimAction {
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }

        match self.vim_state.mode {
            VimMode::Normal => {
                let cmd = c.to_string();
                self.vim_state.handle_normal_command(c, &mut self.content);
                self.commands_used.push(cmd);
                self.check_completion();
                if self.completed {
                    return VimAction::ExerciseComplete;
                }
            }
            VimMode::Insert => {
                if c == '\x1b' {
                    // Escape - return to normal mode and check completion
                    self.vim_state.enter_normal_mode();
                    self.check_completion();
                    if self.completed {
                        return VimAction::ExerciseComplete;
                    }
                } else {
                    self.insert_char(c);
                    self.check_completion();
                    if self.completed {
                        return VimAction::ExerciseComplete;
                    }
                }
            }
            VimMode::Command => {
                if c == '\x1b' {
                    // Escape
                    self.vim_state.enter_normal_mode();
                    self.vim_state.command_buffer.clear();
                } else if c == '\n' || c == '\r' {
                    return self.execute_command();
                } else {
                    self.vim_state.command_buffer.push(c);
                }
            }
            _ => {}
        }

        VimAction::Continue
    }

    pub fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> VimAction {
        use crossterm::event::{KeyCode, KeyModifiers};

        match key.code {
            KeyCode::Char(c) => {
                // Handle Ctrl+R for redo
                if key.modifiers.contains(KeyModifiers::CONTROL) && c == 'r' {
                    self.handle_redo();
                    return VimAction::Continue;
                }
                // Handle 'u' for undo when in normal mode
                if c == 'u' && self.vim_state.mode == VimMode::Normal {
                    self.handle_undo();
                    return VimAction::Continue;
                }
                self.handle_input(c)
            }
            KeyCode::Esc => match self.vim_state.mode {
                VimMode::Normal => VimAction::BackToMenu,
                VimMode::Insert | VimMode::Visual | VimMode::Command => {
                    self.vim_state.enter_normal_mode();
                    self.vim_state.command_buffer.clear();
                    self.check_completion();
                    if self.completed {
                        return VimAction::ExerciseComplete;
                    }
                    VimAction::Continue
                }
            },
            KeyCode::Enter => {
                if self.vim_state.mode == VimMode::Command {
                    self.execute_command()
                } else if self.completed {
                    if self.next_exercise() {
                        VimAction::Continue
                    } else {
                        VimAction::LessonComplete
                    }
                } else {
                    VimAction::Continue
                }
            }
            _ => VimAction::Continue,
        }
    }

    fn handle_undo(&mut self) {
        if let Some(state) = self.vim_state.undo(&self.content) {
            self.content = state.content;
            self.vim_state.cursor_position = state.cursor;
        }
    }

    fn handle_redo(&mut self) {
        if let Some(state) = self.vim_state.redo() {
            self.content = state.content;
            self.vim_state.cursor_position = state.cursor;
        }
    }

    fn insert_char(&mut self, c: char) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            if col <= line_content.len() {
                line_content.insert(col, c);
                self.vim_state.cursor_position.1 += 1;
            }
        }
    }

    fn execute_command(&mut self) -> VimAction {
        let cmd = &self.vim_state.command_buffer;
        match cmd.as_str() {
            "q" | "quit" => {
                return VimAction::BackToMenu;
            }
            "w" | "write" => {
                // Sauvegarder (pas implémenté pour les leçons)
            }
            line if line.starts_with(|c: char| c.is_ascii_digit()) => {
                // :10 -> aller à la ligne 10
                if let Ok(num) = line.parse::<usize>() {
                    self.vim_state.cursor_position.0 = num
                        .saturating_sub(1)
                        .min(self.content.len().saturating_sub(1));
                }
            }
            _ => {}
        }
        self.vim_state.enter_normal_mode();
        self.vim_state.command_buffer.clear();
        VimAction::Continue
    }

    fn check_completion(&mut self) {
        let exercise = &self.lesson.exercises[self.current_exercise_idx];

        // Check if exercise has expected final content
        if let Some(expected) = &exercise.expected_final_content {
            let actual = self.content.join("\n");
            // Normalize by trimming trailing whitespace from both strings
            let actual_normalized = actual.trim_end();
            let expected_normalized = expected.trim_end();
            self.completed = actual_normalized == expected_normalized;
            return;
        }

        // Otherwise, check if cursor is on a target 'X'
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &self.content[line];
            if let Some(ch) = line_content.chars().nth(col) {
                if ch == 'X' {
                    self.completed = true;
                }
            }
        }

        // Or check target position if defined
        if let Some(target) = self.target_position {
            if self.vim_state.cursor_position == target {
                self.completed = true;
            }
        }
    }

    fn next_exercise(&mut self) -> bool {
        if self.current_exercise_idx + 1 < self.lesson.exercises.len() {
            self.current_exercise_idx += 1;
            self.reset_current_exercise();
            true
        } else {
            false
        }
    }

    fn reset_current_exercise(&mut self) {
        let exercise = &self.lesson.exercises[self.current_exercise_idx];
        self.content = Self::parse_content(&exercise.content);
        self.target_position = Self::parse_target(exercise);
        self.completed = false;
        self.start_time = None;
        self.commands_used.clear();
        self.vim_state = VimState::new();
    }

    pub fn current_exercise(&self) -> &Exercise {
        &self.lesson.exercises[self.current_exercise_idx]
    }

    pub fn is_completed(&self) -> bool {
        self.completed
    }

    pub fn vim_state(&self) -> &VimState {
        &self.vim_state
    }

    pub fn content(&self) -> &[String] {
        &self.content
    }

    pub fn lesson(&self) -> &Lesson {
        &self.lesson
    }

    pub fn current_exercise_idx(&self) -> usize {
        self.current_exercise_idx
    }

    pub fn total_exercises(&self) -> usize {
        self.lesson.exercises.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LessonCategory;

    #[test]
    fn test_lesson_21_ex1_completion() {
        // Create exercise
        let exercise = Exercise {
            id: "change_inner_word".to_string(),
            content: "function calculateSum(a, b) {\n  return a + b;\n}".to_string(),
            display_mode: crate::models::DisplayMode::VimCommand,
            hint: None,
            task: None,
            expected_final_content: Some("function add(a, b) {\n  return a + b;\n}".to_string()),
        };

        // Create lesson
        let lesson = Lesson {
            id: "vim_level_21".to_string(),
            level: 21,
            category: LessonCategory::VimTextObjects,
            title: "Word Objects".to_string(),
            description: "Test".to_string(),
            exercises: vec![exercise],
            target_wpm: 0,
            target_accuracy: 100.0,
            focus_keys: vec![],
            hints: vec![],
            estimated_duration_minutes: 5,
        };

        // Create mode
        let mut mode = VimLessonMode::new(lesson);

        // Move cursor to position of 'calculateSum' (line 0, col 12)
        mode.vim_state.cursor_position = (0, 12);

        // Execute ciw: 'c', then 'i', then 'w'
        mode.handle_input('c');
        mode.handle_input('i');
        mode.handle_input('w');

        // Should be in insert mode now, type 'add'
        assert_eq!(mode.vim_state.mode, VimMode::Insert);

        mode.handle_input('a');
        mode.handle_input('d');
        mode.handle_input('d');

        // Check content
        let content_str = mode.content.join("\n");
        eprintln!("Content after typing: {:?}", content_str);

        // Press Escape to exit insert mode and check completion
        let result = mode.handle_input('\x1b');

        eprintln!("Completed: {}", mode.completed);
        eprintln!("Content: {:?}", mode.content.join("\n"));
        eprintln!(
            "Expected: {:?}",
            mode.lesson.exercises[0].expected_final_content
        );

        assert!(mode.completed, "Exercise should be completed");
        assert_eq!(result, VimAction::ExerciseComplete);
    }
}
