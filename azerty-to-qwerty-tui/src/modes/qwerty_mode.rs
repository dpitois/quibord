use std::time::Instant;

use crate::models::{Lesson, Exercise};

pub struct QwertyMode {
    lesson: Lesson,
    current_exercise_idx: usize,
    user_input: String,
    errors: Vec<KeyError>,
    start_time: Option<Instant>,
    is_complete: bool,
}

pub struct KeyError {
    pub position: usize,
    pub expected: char,
    pub pressed: char,
    pub timestamp: Instant,
}

impl QwertyMode {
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
    
    pub fn start(&mut self) {
        self.start_time = Some(Instant::now());
    }
    
    pub fn handle_input(&mut self, c: char) {
        if self.start_time.is_none() {
            self.start();
        }
        
        let exercise = self.current_exercise();
        let position = self.user_input.len();
        
        if let Some(expected) = exercise.content.chars().nth(position) {
            if c == expected {
                self.user_input.push(c);
                self.check_completion();
            } else {
                self.errors.push(KeyError {
                    position,
                    expected,
                    pressed: c,
                    timestamp: Instant::now(),
                });
            }
        }
    }
    
    pub fn handle_backspace(&mut self) {
        self.user_input.pop();
    }
    
    fn check_completion(&mut self) {
        let exercise = self.current_exercise();
        if self.user_input.len() >= exercise.content.len() {
            self.is_complete = true;
        }
    }
    
    pub fn next_exercise(&mut self) -> bool {
        if self.current_exercise_idx + 1 < self.lesson.exercises.len() {
            self.current_exercise_idx += 1;
            self.reset_current_exercise();
            true
        } else {
            false
        }
    }
    
    pub fn reset_current_exercise(&mut self) {
        self.user_input.clear();
        self.errors.clear();
        self.start_time = None;
        self.is_complete = false;
    }
    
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
    
    pub fn calculate_accuracy(&self) -> f64 {
        let total = self.user_input.len() + self.errors.len();
        if total == 0 {
            return 100.0;
        }
        let correct = self.user_input.len() as f64;
        (correct / total as f64) * 100.0
    }
    
    pub fn current_exercise(&self) -> &Exercise {
        &self.lesson.exercises[self.current_exercise_idx]
    }
    
    pub fn is_complete(&self) -> bool {
        self.is_complete
    }
    
    pub fn get_errors(&self) -> &[KeyError] {
        &self.errors
    }
    
    pub fn get_start_time(&self) -> Option<Instant> {
        self.start_time
    }
    
    pub fn get_user_input(&self) -> &str {
        &self.user_input
    }
    
    pub fn get_lesson_title(&self) -> &str {
        &self.lesson.title
    }
    
    pub fn get_progress(&self) -> (usize, usize) {
        (self.current_exercise_idx + 1, self.lesson.exercises.len())
    }
    
    pub fn get_next_key(&self) -> Option<char> {
        let exercise = self.current_exercise();
        exercise.content.chars().nth(self.user_input.len())
    }
    
    pub fn get_error_chars(&self) -> Vec<char> {
        self.errors.iter().map(|e| e.pressed).collect()
    }
}
