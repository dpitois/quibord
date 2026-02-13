//! QWERTY typing mode implementation
//!
//! This module handles the QWERTY typing exercises where users must
//! type displayed text accurately and efficiently.

use std::time::Instant;

use crate::models::{Exercise, Lesson};

/// Manages a QWERTY typing lesson
///
/// Tracks user input, calculates WPM and accuracy, and manages
/// progression through multiple exercises in a lesson.
///
/// # Example
/// ```
/// let lesson = load_lesson("qwerty_level_01");
/// let mut mode = QwertyMode::new(lesson);
///
/// // Simulate typing
/// mode.handle_input('h');
/// mode.handle_input('e');
/// mode.handle_input('l');
/// mode.handle_input('l');
/// mode.handle_input('o');
///
/// let wpm = mode.calculate_wpm();
/// let accuracy = mode.calculate_accuracy();
/// ```
pub struct QwertyMode {
    lesson: Lesson,
    current_exercise_idx: usize,
    user_input: String,
    errors: Vec<KeyError>,
    start_time: Option<Instant>,
    is_complete: bool,
}

/// Records an error during typing
///
/// Stores information about what key was expected and what was actually pressed.
pub struct KeyError {
    /// Position in the exercise text where the error occurred
    #[allow(dead_code)]
    pub position: usize,
    /// The character that was expected
    #[allow(dead_code)]
    pub expected: char,
    /// The character that was actually typed
    pub pressed: char,
    /// When the error occurred
    #[allow(dead_code)]
    pub timestamp: Instant,
}

#[derive(Debug, PartialEq)]
pub enum InputResult {
    Correct,
    Error,
    Complete,
}

#[allow(dead_code)]
impl QwertyMode {
    /// Creates a new QWERTY mode for the given lesson
    ///
    /// # Arguments
    /// * `lesson` - The lesson to practice
    ///
    /// # Example
    /// ```
    /// let lesson = load_lesson("qwerty_level_01");
    /// let mode = QwertyMode::new(lesson);
    /// ```
    pub fn new(lesson: Lesson) -> Self {
        Self {
            lesson,
            current_exercise_idx: 0,
            user_input: String::new(),
            errors: Vec::new(),
            start_time: None,
            is_complete: false,
        }
    }

    /// Starts the exercise timer
    ///
    /// Called automatically on first input, but can be called
    /// manually to start timing earlier.
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
    }

    /// Handles a character input from the user
    ///
    /// Compares the input character to the expected character at the
    /// current position. Correct inputs advance the cursor, incorrect
    /// inputs are recorded as errors.
    ///
    /// # Arguments
    /// * `c` - The character typed by the user
    pub fn handle_input(&mut self, c: char) -> InputResult {
        if self.start_time.is_none() {
            self.start();
        }

        let (expected_char, total_len) = {
            let exercise = self.current_exercise();
            (
                exercise.content.chars().nth(self.user_input.len()),
                exercise.content.len(),
            )
        };

        if let Some(expected) = expected_char {
            if c == expected {
                self.user_input.push(c);
                if self.user_input.len() == total_len {
                    self.is_complete = true;
                    InputResult::Complete
                } else {
                    InputResult::Correct
                }
            } else {
                self.errors.push(KeyError {
                    position: self.user_input.len(),
                    expected,
                    pressed: c,
                    timestamp: Instant::now(),
                });
                InputResult::Error
            }
        } else {
            InputResult::Correct // Should not happen if is_complete is checked
        }
    }

    /// Handles a backspace key press
    ///
    /// Removes the last character from user input.
    pub fn handle_backspace(&mut self) {
        self.user_input.pop();
    }

    /// Moves to the next exercise in the lesson
    ///
    /// Returns `true` if there was a next exercise, `false` if this
    /// was the last exercise.
    ///
    /// # Example
    /// ```
    /// if mode.next_exercise() {
    ///     println!("Starting next exercise!");
    /// } else {
    ///     println!("Lesson complete!");
    /// }
    /// ```
    pub fn next_exercise(&mut self) -> bool {
        if self.current_exercise_idx + 1 < self.lesson.exercises.len() {
            self.current_exercise_idx += 1;
            self.reset_current_exercise();
            true
        } else {
            false
        }
    }

    /// Resets the current exercise to its initial state
    ///
    /// Clears user input, errors, and timer.
    pub fn reset_current_exercise(&mut self) {
        self.user_input.clear();
        self.errors.clear();
        self.start_time = None;
        self.is_complete = false;
    }

    /// Calculates the current WPM (Words Per Minute)
    ///
    /// Uses the formula: (chars / 5) / (minutes elapsed)
    /// Returns 0.0 if no time has elapsed.
    pub fn calculate_wpm(&self) -> f64 {
        if let Some(start) = self.start_time {
            let elapsed = start.elapsed().as_secs_f64() / 60.0;
            if elapsed > 0.0 {
                let chars = self.user_input.len() as f64;
                let words = chars / 5.0;
                return words / elapsed;
            }
        }
        0.0
    }

    /// Calculates the current accuracy percentage
    ///
    /// Formula: (correct_chars / total_attempts) * 100
    /// Returns 100.0 if no input yet.
    pub fn calculate_accuracy(&self) -> f64 {
        let total = self.user_input.len() + self.errors.len();
        if total == 0 {
            return 100.0;
        }
        let correct = self.user_input.len() as f64;
        (correct / total as f64) * 100.0
    }

    /// Gets a reference to the current exercise
    pub fn current_exercise(&self) -> &Exercise {
        &self.lesson.exercises[self.current_exercise_idx]
    }

    /// Checks if the current exercise is complete
    pub fn is_complete(&self) -> bool {
        self.is_complete
    }

    /// Returns the list of typing errors
    pub fn get_errors(&self) -> &[KeyError] {
        &self.errors
    }

    /// Returns when the exercise started
    pub fn get_start_time(&self) -> Option<Instant> {
        self.start_time
    }

    /// Returns the current user input
    pub fn get_user_input(&self) -> &str {
        &self.user_input
    }

    /// Returns the lesson title
    pub fn get_lesson_title(&self) -> &str {
        &self.lesson.title
    }

    /// Returns the lesson ID
    pub fn get_lesson_id(&self) -> &str {
        &self.lesson.id
    }

    /// Returns the progress as (current, total) exercise count
    pub fn get_progress(&self) -> (usize, usize) {
        (self.current_exercise_idx + 1, self.lesson.exercises.len())
    }

    /// Returns the next expected key
    ///
    /// Returns `None` if the exercise is complete.
    pub fn get_next_key(&self) -> Option<char> {
        let exercise = self.current_exercise();
        exercise.content.chars().nth(self.user_input.len())
    }

    /// Returns the characters that were typed incorrectly
    pub fn get_error_chars(&self) -> Vec<char> {
        self.errors.iter().map(|e| e.pressed).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::lesson::{DisplayMode, Exercise, Lesson, LessonCategory};

    fn create_test_lesson() -> Lesson {
        Lesson {
            id: "test_lesson".to_string(),
            level: 1,
            category: LessonCategory::QwertyLetters,
            title: "Test Lesson".to_string(),
            description: "Test".to_string(),
            target_wpm: 30,
            target_accuracy: 95.0,
            focus_keys: vec!['a', 's', 'd', 'f'],
            hints: vec![],
            estimated_duration_minutes: 5,
            exercises: vec![
                Exercise {
                    id: "ex1".to_string(),
                    content: "asdf".to_string(),
                    display_mode: DisplayMode::TypeToCopy,
                    hint: None,
                    task: None,
                    expected_final_content: None,
                    target_position: None,
                    optimal_keystrokes: None,
                },
                Exercise {
                    id: "ex2".to_string(),
                    content: "jkl;".to_string(),
                    display_mode: DisplayMode::TypeToCopy,
                    hint: None,
                    task: None,
                    expected_final_content: None,
                    target_position: None,
                    optimal_keystrokes: None,
                },
            ],
        }
    }

    #[test]
    fn test_qwerty_mode_complete_exercise() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        // Type the first exercise content
        for c in "asdf".chars() {
            mode.handle_input(c);
        }

        assert!(
            mode.is_complete(),
            "Exercise should be complete after typing all chars"
        );
        assert_eq!(mode.get_user_input(), "asdf");
    }

    #[test]
    fn test_qwerty_mode_errors() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        // Type wrong characters
        mode.handle_input('x');
        mode.handle_input('y');

        assert!(!mode.is_complete(), "Should not be complete with errors");
        assert_eq!(mode.get_errors().len(), 2, "Should have 2 errors");
    }

    #[test]
    fn test_qwerty_mode_wpm_calculation() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        // Type some characters
        for c in "asdf".chars() {
            mode.handle_input(c);
        }

        let wpm = mode.calculate_wpm();
        assert!(wpm >= 0.0, "WPM should be non-negative");
    }

    #[test]
    fn test_qwerty_mode_accuracy() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        // Type correct then wrong
        mode.handle_input('a');
        mode.handle_input('x'); // error

        let accuracy = mode.calculate_accuracy();
        assert!(
            accuracy > 0.0 && accuracy <= 100.0,
            "Accuracy should be between 0 and 100"
        );
    }

    #[test]
    fn test_qwerty_mode_next_exercise() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        // Complete first exercise
        for c in "asdf".chars() {
            mode.handle_input(c);
        }

        // Move to next
        let has_next = mode.next_exercise();
        assert!(has_next, "Should have next exercise");
        assert_eq!(mode.get_progress().0, 2, "Should be on exercise 2");
    }

    #[test]
    fn test_qwerty_mode_backspace() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        mode.handle_input('a');
        mode.handle_input('s');
        assert_eq!(mode.get_user_input().len(), 2);

        mode.handle_backspace();
        assert_eq!(mode.get_user_input().len(), 1);
        assert_eq!(mode.get_user_input(), "a");
    }

    #[test]
    fn test_qwerty_mode_reset() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        // Type something
        for c in "as".chars() {
            mode.handle_input(c);
        }

        // Reset
        mode.reset_current_exercise();
        assert!(mode.get_user_input().is_empty());
        assert!(!mode.is_complete());
    }

    #[test]
    fn test_qwerty_mode_get_next_key() {
        let lesson = create_test_lesson();
        let mut mode = QwertyMode::new(lesson);

        assert_eq!(mode.get_next_key(), Some('a'));

        mode.handle_input('a');
        assert_eq!(mode.get_next_key(), Some('s'));
    }
}
