use crate::models::{
    file_dialog::FileDialog,
    vim_command_stats::VimCommandStats,
    vim_state::{VimMode, VimState},
    wpm_tracker::WpmTracker,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub enum SandboxAction {
    Continue,
    BackToMenu,
    OpenFileDialog,
    SaveFile,
    ToggleModified,
    CheatDetected,
}

pub struct SandboxMode {
    vim_state: VimState,
    content: Vec<String>,
    filename: Option<PathBuf>,
    is_modified: bool,
    wpm_tracker: WpmTracker,
    vim_stats: VimCommandStats,
    show_file_dialog: bool,
    file_dialog: Option<FileDialog>,
    macro_pending_register: Option<char>,
    message: Option<String>,
    message_time: Option<std::time::Instant>,
    strict_mode: bool,
}

#[allow(dead_code)]
impl SandboxMode {
    pub fn new() -> anyhow::Result<Self> {
        Self::with_strict_mode(false)
    }

    pub fn with_strict_mode(strict_mode: bool) -> anyhow::Result<Self> {
        let mut vim_stats = VimCommandStats::new();
        vim_stats.record_mode_switch(VimMode::Normal);

        Ok(Self {
            vim_state: VimState::new(),
            content: vec![String::new()],
            filename: None,
            is_modified: false,
            wpm_tracker: WpmTracker::new(),
            vim_stats,
            show_file_dialog: false,
            file_dialog: None,
            macro_pending_register: None,
            message: None,
            message_time: None,
            strict_mode,
        })
    }

    pub fn with_file(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        let mut mode = Self::new()?;
        mode.open_file(path)?;
        Ok(mode)
    }

    pub fn open_file(&mut self, path: impl AsRef<std::path::Path>) -> anyhow::Result<()> {
        let content = fs::read_to_string(path.as_ref())?;
        self.content = content.lines().map(|s| s.to_string()).collect();
        if self.content.is_empty() {
            self.content.push(String::new());
        }
        self.filename = Some(path.as_ref().to_path_buf());
        self.is_modified = false;
        self.vim_state = VimState::new();
        self.wpm_tracker.reset();
        self.vim_stats.reset();
        self.vim_stats.record_mode_switch(VimMode::Normal);
        self.show_message(format!("Opened: {}", path.as_ref().display()));
        Ok(())
    }

    pub fn save_file(&mut self) -> anyhow::Result<()> {
        if let Some(filename) = &self.filename {
            let content = self.content.join("\n");
            fs::write(filename, content)?;
            self.is_modified = false;
            self.show_message(format!("Saved: {}", filename.display()));
            Ok(())
        } else {
            anyhow::bail!("No filename specified. Use :w filename")
        }
    }

    pub fn save_file_as(&mut self, path: impl AsRef<std::path::Path>) -> anyhow::Result<()> {
        let content = self.content.join("\n");
        fs::write(&path, content)?;
        self.filename = Some(path.as_ref().to_path_buf());
        self.is_modified = false;
        self.show_message(format!("Saved: {}", path.as_ref().display()));
        Ok(())
    }

    fn show_message(&mut self, msg: String) {
        self.message = Some(msg);
        self.message_time = Some(std::time::Instant::now());
    }

    pub fn get_message(&self) -> Option<&str> {
        // Clear message after 3 seconds
        if let Some(time) = self.message_time {
            if time.elapsed().as_secs() > 3 {
                return None;
            }
        }
        self.message.as_deref()
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) -> SandboxAction {
        use crossterm::event::KeyEventKind;

        // Handle file dialog mode
        if self.show_file_dialog {
            return self.handle_file_dialog_key(key);
        }

        // Record key for macro if recording
        if self.vim_state.macro_recorder.is_recording {
            self.vim_state.macro_recorder.record_key(key);
        }

        // Check if playing back macro
        if self.vim_state.is_playing_macro() {
            return SandboxAction::Continue;
        }

        // Sous Windows, ignorer les événements Repeat et Release pour éviter les doubles déclenchements
        if key.kind != KeyEventKind::Press {
            return SandboxAction::Continue;
        }

        // Check for strict mode violations (arrow keys)
        if self.strict_mode {
            match key.code {
                KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right |
                KeyCode::PageUp | KeyCode::PageDown | KeyCode::Home | KeyCode::End => {
                    return SandboxAction::CheatDetected;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Char(c) => {
                // Handle Ctrl+R for redo
                if key.modifiers.contains(KeyModifiers::CONTROL) && c == 'r' {
                    self.handle_redo();
                    return SandboxAction::Continue;
                }
                // Handle 'u' for undo when in normal mode
                if c == 'u' && self.vim_state.mode == VimMode::Normal {
                    self.handle_undo();
                    return SandboxAction::Continue;
                }
                self.handle_input(c)
            }
            KeyCode::Esc => match self.vim_state.mode {
                VimMode::Normal => SandboxAction::BackToMenu,
                VimMode::Insert | VimMode::Visual | VimMode::Command | VimMode::Search => {
                    self.vim_state.enter_normal_mode();
                    self.vim_state.command_buffer.clear();
                    self.vim_stats.record_mode_switch(VimMode::Normal);
                    SandboxAction::Continue
                }
            },
            KeyCode::Enter => {
                if self.vim_state.mode == VimMode::Command {
                    self.execute_command()
                } else if self.vim_state.mode == VimMode::Search {
                    self.handle_input('\r')
                } else {
                    SandboxAction::Continue
                }
            }
            KeyCode::Backspace => {
                if self.vim_state.mode == VimMode::Search {
                    self.handle_input('\x08')
                } else {
                    SandboxAction::Continue
                }
            }
            _ => SandboxAction::Continue,
        }
    }

    fn handle_file_dialog_key(&mut self, key: KeyEvent) -> SandboxAction {
        use crossterm::event::KeyEventKind;

        // Sous Windows, ignorer les événements Repeat et Release pour éviter les doubles déclenchements
        if key.kind != KeyEventKind::Press {
            return SandboxAction::Continue;
        }

        if let Some(ref mut dialog) = self.file_dialog {
            match key.code {
                KeyCode::Down => dialog.next(),
                KeyCode::Up => dialog.previous(),
                KeyCode::Enter => {
                    if let Some(path) = dialog.select_current() {
                        self.show_file_dialog = false;
                        if let Err(e) = self.open_file(&path) {
                            self.show_message(format!("Error: {}", e));
                        }
                    }
                }
                KeyCode::Esc => {
                    self.show_file_dialog = false;
                }
                KeyCode::Backspace => {
                    dialog.go_up();
                }
                _ => {}
            }
        }
        SandboxAction::Continue
    }

    fn handle_input(&mut self, c: char) -> SandboxAction {
        // Update mode tracking
        if self.vim_state.mode != self.vim_stats.current_mode.unwrap_or(VimMode::Normal) {
            self.vim_stats.record_mode_switch(self.vim_state.mode);
        }

        // Handle macro recording state
        if let Some(pending) = self.macro_pending_register {
            self.macro_pending_register = None;
            match pending {
                'q' => {
                    if self.vim_state.macro_recorder.is_recording {
                        if self.vim_state.macro_recorder.is_recording_to(c) {
                            self.vim_state.stop_macro_recording();
                            self.show_message(format!("Recorded macro @{}", c));
                        } else {
                            self.vim_state.stop_macro_recording();
                            self.vim_state.start_macro_recording(c);
                            self.show_message(format!("Recording macro @{}...", c));
                        }
                    } else {
                        self.vim_state.start_macro_recording(c);
                        self.show_message(format!("Recording macro @{}...", c));
                    }
                }
                '@' => {
                    self.vim_state.start_macro_playback(c);
                    self.show_message(format!("Playing macro @{}", c));
                }
                _ => {}
            }
            return SandboxAction::Continue;
        }

        match self.vim_state.mode {
            VimMode::Normal => {
                // Handle macro recording/playback trigger
                if c == 'q' {
                    if self.vim_state.macro_recorder.is_recording {
                        self.vim_state.stop_macro_recording();
                        self.show_message("Macro recording stopped".to_string());
                    } else {
                        self.macro_pending_register = Some('q');
                    }
                    return SandboxAction::Continue;
                }

                if c == '@' {
                    self.macro_pending_register = Some('@');
                    return SandboxAction::Continue;
                }

                let cmd = c.to_string();
                self.vim_state.handle_normal_command(c, &mut self.content);
                self.vim_stats.record_command(&cmd);
                self.mark_modified_if_needed(&cmd);
                self.wpm_tracker.record_char();
            }
            VimMode::Insert => {
                if c == '\x1b' {
                    // Escape - return to normal mode
                    self.vim_state.enter_normal_mode();
                    self.vim_stats.record_mode_switch(VimMode::Normal);
                } else {
                    self.insert_char(c);
                    self.wpm_tracker.record_char();
                }
            }
            VimMode::Command => {
                if c == '\x1b' {
                    // Escape
                    self.vim_state.enter_normal_mode();
                    self.vim_state.command_buffer.clear();
                    self.vim_stats.record_mode_switch(VimMode::Normal);
                } else if c == '\n' || c == '\r' {
                    return self.execute_command();
                } else {
                    self.vim_state.command_buffer.push(c);
                }
            }
            VimMode::Search => {
                self.vim_state.handle_search_input(c, &mut self.content);
                if self.vim_state.mode == VimMode::Normal {
                    self.vim_stats.record_mode_switch(VimMode::Normal);
                }
            }
            _ => {}
        }

        SandboxAction::Continue
    }

    fn mark_modified_if_needed(&mut self, cmd: &str) {
        // Mark as modified for editing commands
        if matches!(
            cmd.as_bytes().first(),
            Some(b'i' | b'a' | b'o' | b'c' | b'd' | b'x' | b'r' | b'p' | b'P')
        ) {
            self.is_modified = true;
        }
    }

    fn handle_undo(&mut self) {
        if let Some(state) = self.vim_state.undo(&self.content) {
            self.content = state.content;
            self.vim_state.cursor_position = state.cursor;
            self.is_modified = true;
        }
    }

    fn handle_redo(&mut self) {
        if let Some(state) = self.vim_state.redo() {
            self.content = state.content;
            self.vim_state.cursor_position = state.cursor;
            self.is_modified = true;
        }
    }

    fn insert_char(&mut self, c: char) {
        let (line, col) = self.vim_state.cursor_position;
        if line < self.content.len() {
            let line_content = &mut self.content[line];
            if col <= line_content.len() {
                line_content.insert(col, c);
                self.vim_state.cursor_position.1 += 1;
                self.is_modified = true;
            }
        }
    }

    fn execute_command(&mut self) -> SandboxAction {
        let cmd = self.vim_state.command_buffer.clone();
        let parts: Vec<&str> = cmd.split_whitespace().collect();

        match parts.first().copied() {
            Some("q") | Some("quit") => {
                if self.is_modified {
                    self.show_message("Unsaved changes! Use :q! to force quit".to_string());
                } else {
                    return SandboxAction::BackToMenu;
                }
            }
            Some("q!") => {
                return SandboxAction::BackToMenu;
            }
            Some("w") | Some("write") => {
                if parts.len() > 1 {
                    // :w filename
                    let filename = parts[1..].join(" ");
                    if let Err(e) = self.save_file_as(&filename) {
                        self.show_message(format!("Error saving: {}", e));
                    }
                } else {
                    return SandboxAction::SaveFile;
                }
            }
            Some("e") | Some("edit") => {
                if parts.len() > 1 {
                    let filename = parts[1..].join(" ");
                    if self.is_modified {
                        self.show_message("Unsaved changes! Save first or use :e!".to_string());
                    } else if let Err(e) = self.open_file(&filename) {
                        self.show_message(format!("Error opening: {}", e));
                    }
                } else {
                    return SandboxAction::OpenFileDialog;
                }
            }
            Some("e!") => {
                if parts.len() > 1 {
                    let filename = parts[1..].join(" ");
                    if let Err(e) = self.open_file(&filename) {
                        self.show_message(format!("Error opening: {}", e));
                    }
                } else if let Some(ref filename) = self.filename {
                    let filename = filename.clone();
                    if let Err(e) = self.open_file(&filename) {
                        self.show_message(format!("Error reopening: {}", e));
                    }
                }
            }
            Some("wq") => {
                if let Err(e) = self.save_file() {
                    self.show_message(format!("Error saving: {}", e));
                } else {
                    return SandboxAction::BackToMenu;
                }
            }
            Some(line) if line.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                // :10 -> go to line 10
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
        self.vim_stats.record_mode_switch(VimMode::Normal);
        SandboxAction::Continue
    }

    pub fn process_macro_playback(&mut self) -> SandboxAction {
        while let Some(key) = self.vim_state.get_next_macro_key() {
            let action = self.handle_key_event(key);
            if action != SandboxAction::Continue {
                return action;
            }
        }
        SandboxAction::Continue
    }

    pub fn should_process_macro(&self) -> bool {
        self.vim_state.is_playing_macro()
    }

    pub fn open_file_dialog(&mut self) -> anyhow::Result<()> {
        self.file_dialog = Some(FileDialog::new()?);
        self.show_file_dialog = true;
        Ok(())
    }

    // Getters
    pub fn vim_state(&self) -> &VimState {
        &self.vim_state
    }

    pub fn content(&self) -> &[String] {
        &self.content
    }

    pub fn filename(&self) -> Option<&PathBuf> {
        self.filename.as_ref()
    }

    pub fn is_modified(&self) -> bool {
        self.is_modified
    }

    pub fn wpm_tracker(&self) -> &WpmTracker {
        &self.wpm_tracker
    }

    pub fn vim_stats(&self) -> &VimCommandStats {
        &self.vim_stats
    }

    pub fn show_file_dialog(&self) -> bool {
        self.show_file_dialog
    }

    pub fn file_dialog(&self) -> Option<&FileDialog> {
        self.file_dialog.as_ref()
    }

    pub fn file_dialog_mut(&mut self) -> Option<&mut FileDialog> {
        self.file_dialog.as_mut()
    }
}

impl Default for SandboxMode {
    fn default() -> Self {
        Self::new().expect("Failed to create sandbox mode")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_new() {
        let sandbox = SandboxMode::new();
        assert!(sandbox.is_ok());
    }

    #[test]
    fn test_sandbox_content_initialization() {
        let sandbox = SandboxMode::new().unwrap();
        assert_eq!(sandbox.content().len(), 1);
        assert_eq!(sandbox.content()[0], "");
    }

    #[test]
    fn test_command_mode_switching() {
        let mut sandbox = SandboxMode::new().unwrap();

        // Start in normal mode
        assert_eq!(sandbox.vim_state().mode, VimMode::Normal);

        // Enter insert mode
        sandbox.handle_input('i');
        assert_eq!(sandbox.vim_state().mode, VimMode::Insert);

        // Exit to normal mode
        sandbox.handle_input('\x1b');
        assert_eq!(sandbox.vim_state().mode, VimMode::Normal);

        // Check mode was tracked
        assert!(sandbox.vim_stats().mode_switches > 0);
    }

    #[test]
    fn test_modified_flag_on_insert() {
        let mut sandbox = SandboxMode::new().unwrap();

        assert!(!sandbox.is_modified());

        sandbox.handle_input('i');
        sandbox.handle_input('H');
        sandbox.handle_input('\x1b');

        assert!(sandbox.is_modified());
    }
}
