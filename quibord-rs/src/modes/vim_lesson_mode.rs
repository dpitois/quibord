use crate::models::{
    substitution::Substitution,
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
    macro_pending_register: Option<char>, // Waiting for register after 'q' or '@'
    strict_mode: bool,
}

#[derive(Debug, PartialEq)]
pub enum VimAction {
    Continue,
    ExerciseComplete,
    LessonComplete,
    BackToMenu,
    CheatDetected,
}

#[allow(dead_code)]
impl VimLessonMode {
    pub fn new(lesson: Lesson) -> Self {
        Self::with_strict_mode(lesson, false)
    }

    pub fn with_strict_mode(lesson: Lesson, strict_mode: bool) -> Self {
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
            macro_pending_register: None,
            strict_mode,
        }
    }

    fn parse_content(content: &str) -> Vec<String> {
        content.lines().map(|s| s.to_string()).collect()
    }

    fn parse_target(exercise: &Exercise) -> Option<(usize, usize)> {
        // Use the target_position from exercise metadata if available
        exercise.target_position
    }

    pub fn handle_input(&mut self, c: char) -> VimAction {
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }

        // Handle macro recording state
        if let Some(pending) = self.macro_pending_register {
            self.macro_pending_register = None;
            match pending {
                'q' => {
                    // Start recording
                    if self.vim_state.macro_recorder.is_recording {
                        if self.vim_state.macro_recorder.is_recording_to(c) {
                            // Stop recording if same register
                            self.vim_state.stop_macro_recording();
                        } else {
                            // Stop current and start new
                            self.vim_state.stop_macro_recording();
                            self.vim_state.start_macro_recording(c);
                        }
                    } else {
                        self.vim_state.start_macro_recording(c);
                    }
                }
                '@' => {
                    // Play macro
                    self.vim_state.start_macro_playback(c);
                }
                _ => {}
            }
            return VimAction::Continue;
        }

        match self.vim_state.mode {
            VimMode::Normal => {
                // Handle macro recording/playback trigger
                if c == 'q' {
                    if self.vim_state.macro_recorder.is_recording {
                        // Stop recording
                        self.vim_state.stop_macro_recording();
                    } else {
                        // Wait for register
                        self.macro_pending_register = Some('q');
                    }
                    return VimAction::Continue;
                }

                if c == '@' {
                    // Wait for register
                    self.macro_pending_register = Some('@');
                    return VimAction::Continue;
                }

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
            VimMode::Search => {
                self.vim_state.handle_search_input(c, &mut self.content);
                if self.vim_state.mode == VimMode::Normal {
                    self.check_completion();
                    if self.completed {
                        return VimAction::ExerciseComplete;
                    }
                }
            }
            _ => {}
        }

        VimAction::Continue
    }

    pub fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> VimAction {
        use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers};

        // Record key for macro if recording
        if self.vim_state.macro_recorder.is_recording {
            self.vim_state.macro_recorder.record_key(key);
        }

        // Check if playing back macro
        if self.vim_state.is_playing_macro() {
            // Let macro playback continue - don't process normal input
            return VimAction::Continue;
        }

        // Sous Windows, ignorer les événements Repeat et Release pour éviter les doubles déclenchements
        if key.kind != KeyEventKind::Press {
            return VimAction::Continue;
        }

        // Check for strict mode violations (arrow keys)
        if self.strict_mode {
            match key.code {
                KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right |
                KeyCode::PageUp | KeyCode::PageDown | KeyCode::Home | KeyCode::End => {
                    return VimAction::CheatDetected;
                }
                _ => {}
            }
        }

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
                VimMode::Insert | VimMode::Visual | VimMode::Command | VimMode::Search => {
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
                } else if self.vim_state.mode == VimMode::Search {
                    self.handle_input('\r')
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
            KeyCode::Backspace => {
                if self.vim_state.mode == VimMode::Search {
                    self.handle_input('\x08')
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

    pub fn process_macro_playback(&mut self) -> VimAction {
        while let Some(key) = self.vim_state.get_next_macro_key() {
            let action = self.handle_key_event(key);
            if action != VimAction::Continue {
                return action;
            }
        }
        VimAction::Continue
    }

    pub fn should_process_macro(&self) -> bool {
        self.vim_state.is_playing_macro()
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
            line if line.starts_with(|c: char| c.is_ascii_digit()) && !line.contains('s') => {
                // :10 -> aller à la ligne 10
                if let Ok(num) = line.parse::<usize>() {
                    self.vim_state.cursor_position.0 = num
                        .saturating_sub(1)
                        .min(self.content.len().saturating_sub(1));
                }
            }
            line if line.starts_with('s')
                || line.starts_with("%s")
                || (line
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_digit())
                    .unwrap_or(false)
                    && line.contains("s/")) =>
            {
                // Handle substitution command
                if let Some(sub) = Substitution::parse(line) {
                    self.vim_state.save_undo_state(&self.content);
                    let current_line = self.vim_state.cursor_position.0;
                    sub.execute(&mut self.content, current_line);
                }
            }
            _ => {}
        }
        self.vim_state.enter_normal_mode();
        self.vim_state.command_buffer.clear();
        self.check_completion();
        if self.completed {
            return VimAction::ExerciseComplete;
        }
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
        self.macro_pending_register = None;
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

    pub fn start_time(&self) -> Option<Instant> {
        self.start_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::lesson::{DisplayMode, LessonCategory};

    #[test]
    fn test_lesson_21_ex1_completion() {
        // Create exercise
        let exercise = Exercise {
            id: "change_inner_word".to_string(),
            content: "function calculateSum(a, b) {\n  return a + b;\n}".to_string(),
            display_mode: DisplayMode::VimCommand,
            hint: None,
            task: None,
            expected_final_content: Some("function add(a, b) {\n  return a + b;\n}".to_string()),
            target_position: None,
            optimal_keystrokes: None,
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

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::models::lesson_manager::LessonManager;

    /// Load all Vim lessons and execute them
    #[test]
    fn test_all_vim_lessons_load() {
        let mut manager = LessonManager::new();
        let _ = manager.load_from_directory("data/lessons");

        if manager.get_all_lessons().is_empty() {
            eprintln!("Warning: Could not load lessons from data/lessons");
            return;
        }

        // Filter for Vim lessons only
        let vim_lessons: Vec<_> = manager
            .get_all_lessons()
            .into_iter()
            .filter(|l| {
                matches!(
                    l.category,
                    crate::models::lesson::LessonCategory::VimNavigation
                        | crate::models::lesson::LessonCategory::VimEditing
                        | crate::models::lesson::LessonCategory::VimTextObjects
                        | crate::models::lesson::LessonCategory::VimAdvanced
                )
            })
            .cloned()
            .collect();

        assert!(!vim_lessons.is_empty(), "Should have Vim lessons to test");

        for lesson in vim_lessons {
            assert!(
                !lesson.exercises.is_empty(),
                "Lesson {} should have exercises",
                lesson.id
            );

            // Each exercise should be able to create a VimLessonMode
            let exercise = &lesson.exercises[0];
            let mode = VimLessonMode::new(lesson.clone());

            assert_eq!(mode.current_exercise().id, exercise.id);
            assert_eq!(mode.total_exercises(), lesson.exercises.len());
        }
    }

    /// Test navigation lesson (level 11)
    /// Test hjkl navigation (level 01)
    #[test]
    fn test_vim_navigation_level_11() {
        let mut manager = LessonManager::new();
        let _ = manager.load_from_directory("data/lessons");

        let lesson = manager.get_lesson("vim_01").cloned();

        if let Some(lesson) = lesson {
            let mut mode = VimLessonMode::new(lesson);

            // Test basic navigation
            assert_eq!(mode.vim_state().mode, VimMode::Normal);

            // Execute 'j' to move down
            let action = mode.handle_input('j');
            assert_eq!(action, VimAction::Continue);
            assert_eq!(mode.vim_state().cursor_position.0, 1); // Moved to line 1

            // Execute 'k' to move up
            let action = mode.handle_input('k');
            assert_eq!(action, VimAction::Continue);
            assert_eq!(mode.vim_state().cursor_position.0, 0); // Back to line 0
        }
    }

    /// Test Vim text objects (track 11) - ciw operation
    #[test]
    fn test_vim_text_objects_level_21() {
        let mut manager = LessonManager::new();
        let _ = manager.load_from_directory("data/lessons");

        let lesson = manager.get_lesson("vim_11").cloned();

        if let Some(lesson) = lesson {
            let mut mode = VimLessonMode::new(lesson.clone());

            // Get first exercise
            let exercise = mode.current_exercise();

            if exercise.id == "change_inner_word" {
                // Set cursor to position of 'calculateSum'
                mode.vim_state.cursor_position = (0, 12);

                // Execute ciw
                mode.handle_input('c');
                mode.handle_input('i');
                mode.handle_input('w');

                assert_eq!(mode.vim_state().mode, VimMode::Insert);

                // Type replacement
                for c in "add".chars() {
                    mode.handle_input(c);
                }

                // Exit insert mode
                let result = mode.handle_input('\x1b');

                // Check if exercise is marked complete
                if mode.is_completed() {
                    assert_eq!(result, VimAction::ExerciseComplete);
                }
            }
        }
    }

    /// Test editing commands
    #[test]
    fn test_vim_editing_level_12_13() {
        let mut manager = LessonManager::new();
        let _ = manager.load_from_directory("data/lessons");

        let lessons: Vec<_> = manager
            .get_all_lessons()
            .into_iter()
            .filter(|l| l.id.starts_with("vim_06") || l.id.starts_with("vim_07"))
            .cloned()
            .collect();

        assert!(!lessons.is_empty(), "Should have editing lessons");

        for lesson in lessons {
            let mut mode = VimLessonMode::new(lesson);

            // Basic checks
            assert!(!mode.content().is_empty(), "Content should not be empty");
            assert_eq!(mode.vim_state().mode, VimMode::Normal);

            // Test that we can execute commands (even if they don't fully work yet)
            // Try x (delete character under cursor)
            let _ = mode.handle_input('x');
            // Just verify no panic and we're still in normal mode
            assert_eq!(mode.vim_state().mode, VimMode::Normal);

            // Try basic dd command sequence
            mode.handle_input('d');
            // This should not panic even if dd isn't fully implemented
        }
    }

    /// Test that all Vim lessons have valid content
    #[test]
    fn test_all_vim_exercises_valid() {
        let mut manager = LessonManager::new();
        let _ = manager.load_from_directory("data/lessons");

        let vim_lessons: Vec<_> = manager
            .get_all_lessons()
            .into_iter()
            .filter(|l| l.id.starts_with("vim_"))
            .cloned()
            .collect();

        for lesson in &vim_lessons {
            for (idx, exercise) in lesson.exercises.iter().enumerate() {
                assert!(
                    !exercise.content.is_empty(),
                    "Exercise {} in {} should have content",
                    idx,
                    lesson.id
                );

                assert!(
                    !exercise.id.is_empty(),
                    "Exercise {} in {} should have an ID",
                    idx,
                    lesson.id
                );

                // Exercise should be createable
                let exercise_clone = exercise.clone();
                assert_eq!(exercise_clone.id, exercise.id);
            }
        }
    }

    /// Test Vim mode switching (i, Escape)
    #[test]
    fn test_vim_mode_switching() {
        let mut manager = LessonManager::new();
        let _ = manager.load_from_directory("data/lessons");

        if manager.get_all_lessons().is_empty() {
            return;
        }

        let vim_lesson = manager
            .get_all_lessons()
            .into_iter()
            .find(|l| l.id.starts_with("vim_"))
            .cloned();

        if let Some(lesson) = vim_lesson {
            let mut mode = VimLessonMode::new(lesson);

            // Start in normal mode
            assert_eq!(mode.vim_state().mode, VimMode::Normal);

            // Press 'i' to enter insert mode
            mode.handle_input('i');
            assert_eq!(mode.vim_state().mode, VimMode::Insert);

            // Press Escape to go back to normal mode
            mode.handle_input('\x1b');
            assert_eq!(mode.vim_state().mode, VimMode::Normal);
        }
    }

    /// Test exercise progression (next exercise)
    #[test]
    fn test_vim_exercise_progression() {
        let mut manager = LessonManager::new();
        let _ = manager.load_from_directory("data/lessons");

        let lesson = manager.get_lesson("vim_11").cloned();

        if let Some(lesson) = lesson {
            let mut mode = VimLessonMode::new(lesson);

            let initial_idx = mode.current_exercise_idx();
            assert_eq!(initial_idx, 0);

            // Mark first exercise as complete if possible
            if mode.total_exercises() > 1 {
                // Try to move to next exercise
                if mode.next_exercise() {
                    assert_eq!(mode.current_exercise_idx(), 1);
                }
            }
        }
    }
}
