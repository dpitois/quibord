use crossterm::event::KeyEvent;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct MacroRecorder {
    pub is_recording: bool,
    pub current_register: Option<char>,
    pub registers: HashMap<char, Vec<KeyEvent>>,
}

#[allow(dead_code)]
impl MacroRecorder {
    pub fn new() -> Self {
        Self {
            is_recording: false,
            current_register: None,
            registers: HashMap::new(),
        }
    }

    pub fn start_recording(&mut self, register: char) {
        self.is_recording = true;
        self.current_register = Some(register);
        self.registers.insert(register, Vec::new());
    }

    pub fn stop_recording(&mut self) {
        self.is_recording = false;
        self.current_register = None;
    }

    pub fn is_recording_to(&self, register: char) -> bool {
        self.is_recording && self.current_register == Some(register)
    }

    pub fn record_key(&mut self, key: KeyEvent) {
        if let Some(register) = self.current_register {
            if let Some(keys) = self.registers.get_mut(&register) {
                keys.push(key);
            }
        }
    }

    pub fn get_macro(&self, register: char) -> Option<&Vec<KeyEvent>> {
        self.registers.get(&register)
    }

    pub fn has_macro(&self, register: char) -> bool {
        self.registers.contains_key(&register)
    }

    pub fn clear_register(&mut self, register: char) {
        self.registers.remove(&register);
    }
}

impl Default for MacroRecorder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn test_macro_recording() {
        let mut recorder = MacroRecorder::new();

        // Start recording to register 'a'
        recorder.start_recording('a');
        assert!(recorder.is_recording);
        assert_eq!(recorder.current_register, Some('a'));

        // Record some keys
        recorder.record_key(KeyEvent::from(KeyCode::Char('i')));
        recorder.record_key(KeyEvent::from(KeyCode::Char('h')));
        recorder.record_key(KeyEvent::from(KeyCode::Char('e')));
        recorder.record_key(KeyEvent::from(KeyCode::Char('l')));
        recorder.record_key(KeyEvent::from(KeyCode::Char('l')));
        recorder.record_key(KeyEvent::from(KeyCode::Char('o')));

        // Stop recording
        recorder.stop_recording();
        assert!(!recorder.is_recording);
        assert_eq!(recorder.current_register, None);

        // Check macro was saved
        assert!(recorder.has_macro('a'));
        let keys = recorder.get_macro('a').unwrap();
        assert_eq!(keys.len(), 6);
    }

    #[test]
    fn test_multiple_registers() {
        let mut recorder = MacroRecorder::new();

        // Record macro 'a'
        recorder.start_recording('a');
        recorder.record_key(KeyEvent::from(KeyCode::Char('d')));
        recorder.record_key(KeyEvent::from(KeyCode::Char('d')));
        recorder.stop_recording();

        // Record macro 'b'
        recorder.start_recording('b');
        recorder.record_key(KeyEvent::from(KeyCode::Char('c')));
        recorder.record_key(KeyEvent::from(KeyCode::Char('w')));
        recorder.stop_recording();

        // Check both macros exist
        assert!(recorder.has_macro('a'));
        assert!(recorder.has_macro('b'));

        let macro_a = recorder.get_macro('a').unwrap();
        let macro_b = recorder.get_macro('b').unwrap();

        assert_eq!(macro_a.len(), 2);
        assert_eq!(macro_b.len(), 2);
    }
}
