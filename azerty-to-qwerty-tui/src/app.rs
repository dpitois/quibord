use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io;

use crate::models::{Lesson, LessonCategory, LessonManager, Session};
use crate::modes::{
    LessonSelection, QwertyMode, SandboxAction, SandboxMode, StatsView, VimAction, VimLessonMode,
};
use crate::stats_manager::StatsManager;
use crate::ui::widgets::{KeyboardWidget, TypingArea, VimContentWidget};

pub struct App {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    should_quit: bool,
    lesson_manager: LessonManager,
    stats_manager: StatsManager,
    current_mode: AppMode,
}

pub enum AppMode {
    LessonSelection(LessonSelection),
    Qwerty(QwertyMode),
    Vim(VimLessonMode),
    Stats(StatsView),
    Sandbox(SandboxMode),
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;

        let mut lesson_manager = LessonManager::new();
        lesson_manager.load_from_directory("data/lessons")?;

        let stats_manager = StatsManager::new()?;

        // Create lesson selection with cloned lessons
        let lessons: Vec<Lesson> = lesson_manager
            .get_all_lessons()
            .iter()
            .map(|l| (*l).clone())
            .collect();

        Ok(Self {
            terminal,
            should_quit: false,
            lesson_manager,
            stats_manager,
            current_mode: AppMode::LessonSelection(LessonSelection::new(lessons)),
        })
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        while !self.should_quit {
            self.terminal.draw(|f| match &self.current_mode {
                AppMode::LessonSelection(selection) => {
                    selection.render(f, f.size());
                }
                AppMode::Qwerty(qwerty_mode) => {
                    Self::render_qwerty_mode(f, qwerty_mode);
                }
                AppMode::Vim(vim_mode) => {
                    Self::render_vim_mode(f, vim_mode);
                }
                AppMode::Stats(stats_view) => {
                    stats_view.render(f, f.size());
                }
                AppMode::Sandbox(sandbox_mode) => {
                    Self::render_sandbox_mode(f, sandbox_mode);
                }
            })?;

            if let Event::Key(key) = event::read()? {
                self.handle_key_event(key)?;
            }
        }
        Ok(())
    }

    fn render_qwerty_mode(frame: &mut ratatui::Frame, qwerty_mode: &QwertyMode) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Header avec stats
                Constraint::Min(5),     // Texte à taper
                Constraint::Length(12), // Clavier
                Constraint::Length(3),  // Footer
            ])
            .split(frame.size());

        // Header avec stats
        let wpm = qwerty_mode.calculate_wpm();
        let accuracy = qwerty_mode.calculate_accuracy();
        let (current, total) = qwerty_mode.get_progress();
        let header_text = format!(
            "{} | WPM: {:.1} | Accuracy: {:.1}% | Progress: {}/{}",
            qwerty_mode.get_lesson_title(),
            wpm,
            accuracy,
            current,
            total
        );

        let header = Paragraph::new(header_text).block(Block::default().borders(Borders::ALL));
        frame.render_widget(header, main_layout[0]);

        // Zone de texte
        let exercise = qwerty_mode.current_exercise();
        let text_block = Block::default()
            .title("Type this text")
            .borders(Borders::ALL);
        let text_area = text_block.inner(main_layout[1]);
        frame.render_widget(text_block, main_layout[1]);

        let typing_area = TypingArea::new(&exercise.content, qwerty_mode.get_user_input());
        frame.render_widget(typing_area, text_area);

        // Clavier
        let next_key = qwerty_mode.get_next_key();
        let error_chars = qwerty_mode.get_error_chars();

        let keyboard = KeyboardWidget::new()
            .highlight(next_key.unwrap_or(' '))
            .with_errors(error_chars);

        let keyboard_block = Block::default().title("Keyboard").borders(Borders::ALL);
        let keyboard_area = keyboard_block.inner(main_layout[2]);
        frame.render_widget(keyboard_block, main_layout[2]);
        frame.render_widget(keyboard, keyboard_area);

        // Footer
        let footer_text = if qwerty_mode.is_complete() {
            "Exercise complete! Press Enter for next, R to retry, Esc to menu"
        } else {
            "Type the text above | Esc: Menu | Backspace: Delete"
        };

        let footer = Paragraph::new(footer_text).block(Block::default().borders(Borders::ALL));
        frame.render_widget(footer, main_layout[3]);
    }

    fn render_vim_mode(frame: &mut ratatui::Frame, vim_mode: &VimLessonMode) {
        use ratatui::layout::{Constraint, Direction, Layout};
        use ratatui::widgets::{Block, Borders, Paragraph};

        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header avec info leçon
                Constraint::Min(10),   // Contenu Vim + Task panel
                Constraint::Length(3), // Cheat sheet
                Constraint::Length(3), // Footer
            ])
            .split(frame.size());

        // Header avec stats
        let exercise = vim_mode.current_exercise();
        let progress = format!(
            "{}/{}",
            vim_mode.current_exercise_idx() + 1,
            vim_mode.total_exercises()
        );
        let mode_indicator = match vim_mode.vim_state().mode {
            crate::models::vim_state::VimMode::Normal => "NORMAL",
            crate::models::vim_state::VimMode::Insert => "INSERT",
            crate::models::vim_state::VimMode::Visual => "VISUAL",
            crate::models::vim_state::VimMode::Command => "COMMAND",
            crate::models::vim_state::VimMode::Search => "SEARCH",
        };

        let header_text = format!(
            "{} | Exercise: {} | Mode: {}",
            vim_mode.lesson().title,
            progress,
            mode_indicator
        );

        let header = Paragraph::new(header_text).block(Block::default().borders(Borders::ALL));
        frame.render_widget(header, main_layout[0]);

        // Layout horizontal pour l'éditeur Vim (gauche) et le panel d'info (droite)
        let content_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(70), // Éditeur Vim
                Constraint::Percentage(30), // Panel de description
            ])
            .split(main_layout[1]);

        // Zone de contenu Vim (gauche)
        let content_block = Block::default().title("Vim Editor").borders(Borders::ALL);
        let content_area = content_block.inner(content_layout[0]);
        frame.render_widget(content_block, content_layout[0]);

        let vim_content = VimContentWidget::new(
            vim_mode.content(),
            vim_mode.vim_state().cursor_position,
            vim_mode.vim_state().mode,
        );
        frame.render_widget(vim_content, content_area);

        // Panel de description (droite)
        let task_text = exercise.task.as_deref().unwrap_or("No task description");
        let hint_text = exercise.hint.as_deref().unwrap_or("");

        let info_text = format!(
            "Task:\n{}\n\nHint:\n{}",
            task_text,
            if hint_text.is_empty() {
                "No hint available"
            } else {
                hint_text
            }
        );

        let info_block = Block::default()
            .title("Exercise Info")
            .borders(Borders::ALL);
        let info_paragraph = Paragraph::new(info_text).block(info_block);
        frame.render_widget(info_paragraph, content_layout[1]);

        // Cheat sheet
        let cheat_text = match vim_mode.vim_state().mode {
            crate::models::vim_state::VimMode::Normal => {
                "hjkl:nav | i:insert | v:visual | ::command | /:search | q/@:macro"
            }
            crate::models::vim_state::VimMode::Insert => "ESC:normal | Type to insert",
            crate::models::vim_state::VimMode::Visual => {
                "ESC:normal | d:delete | y:yank | c:change"
            }
            crate::models::vim_state::VimMode::Command => {
                "ESC:cancel | Enter:execute | :s/old/new/g"
            }
            crate::models::vim_state::VimMode::Search => "Type pattern | Enter:search | Esc:cancel",
        };
        let cheat_block = Block::default().title("Cheat Sheet").borders(Borders::ALL);
        let cheat_paragraph = Paragraph::new(cheat_text).block(cheat_block);
        frame.render_widget(cheat_paragraph, main_layout[2]);

        // Footer
        let footer_text: String = if vim_mode.is_completed() {
            "Exercise complete! Press Enter for next, Esc to menu".to_string()
        } else {
            match vim_mode.vim_state().mode {
                crate::models::vim_state::VimMode::Normal => {
                    "hjkl: navigate | i: insert | ::command | /:search | Esc: menu".to_string()
                }
                crate::models::vim_state::VimMode::Insert => {
                    "Type to insert | Esc: normal mode".to_string()
                }
                crate::models::vim_state::VimMode::Visual => {
                    "Visual mode | Esc: normal".to_string()
                }
                crate::models::vim_state::VimMode::Command => {
                    let cmd = &vim_mode.vim_state().command_buffer;
                    format!(":{} | Enter: execute | Esc: cancel", cmd)
                }
                crate::models::vim_state::VimMode::Search => {
                    let pattern = &vim_mode.vim_state().search_state.pattern;
                    format!("/{} | Enter: search | Esc: cancel", pattern)
                }
            }
        };

        let footer = Paragraph::new(footer_text).block(Block::default().borders(Borders::ALL));
        frame.render_widget(footer, main_layout[3]);
    }

    fn render_sandbox_mode(frame: &mut ratatui::Frame, sandbox_mode: &SandboxMode) {
        use ratatui::layout::{Constraint, Direction, Layout};
        use ratatui::style::{Color, Style};
        use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};

        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header with file info
                Constraint::Min(10),   // Editor content
                Constraint::Length(5), // Stats bar
                Constraint::Length(3), // Footer
            ])
            .split(frame.size());

        // Header with file info
        let filename = sandbox_mode
            .filename()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled".to_string());
        let modified_indicator = if sandbox_mode.is_modified() {
            " [+]"
        } else {
            ""
        };
        let header_text = format!("{}{}", filename, modified_indicator);

        let header = Paragraph::new(header_text).block(Block::default().borders(Borders::ALL));
        frame.render_widget(header, main_layout[0]);

        // Check if file dialog is shown
        if sandbox_mode.show_file_dialog() {
            // Render file dialog overlay
            let dialog_area = Self::centered_rect(60, 60, frame.size());
            frame.render_widget(Clear, dialog_area);

            let dialog_block = Block::default()
                .title(format!(
                    "Open File - {}",
                    sandbox_mode.file_dialog().unwrap().current_dir().display()
                ))
                .borders(Borders::ALL);

            if let Some(dialog) = sandbox_mode.file_dialog() {
                let items: Vec<ListItem> = dialog
                    .get_files()
                    .iter()
                    .enumerate()
                    .map(|(i, path)| {
                        let name = if i == 0 && dialog.current_dir().parent().is_some() {
                            "../".to_string()
                        } else {
                            format!(
                                "{}{}",
                                path.file_name().unwrap_or_default().to_string_lossy(),
                                if path.is_dir() { "/" } else { "" }
                            )
                        };
                        let style = if i == dialog.selected_index() {
                            Style::default().bg(Color::Blue)
                        } else {
                            Style::default()
                        };
                        ListItem::new(name).style(style)
                    })
                    .collect();

                let list = List::new(items).block(dialog_block);
                frame.render_widget(list, dialog_area);
            }
        } else {
            // Editor content
            let content_block = Block::default()
                .title(format!(
                    "Vim Sandbox - Mode: {:?}",
                    sandbox_mode.vim_state().mode
                ))
                .borders(Borders::ALL);
            let content_area = content_block.inner(main_layout[1]);
            frame.render_widget(content_block, main_layout[1]);

            let vim_content = VimContentWidget::new(
                sandbox_mode.content(),
                sandbox_mode.vim_state().cursor_position,
                sandbox_mode.vim_state().mode,
            );
            frame.render_widget(vim_content, content_area);
        }

        // Stats bar
        let wpm = sandbox_mode.wpm_tracker().current_wpm();
        let total_commands = sandbox_mode.vim_stats().total_commands();
        let mode_switches = sandbox_mode.vim_stats().mode_switches;

        let stats_text = format!(
            "WPM: {:.1} | Commands: {} | Mode Switches: {} | :e to open | :w to save | Esc for menu",
            wpm, total_commands, mode_switches
        );
        let stats = Paragraph::new(stats_text).block(Block::default().borders(Borders::TOP));
        frame.render_widget(stats, main_layout[2]);

        // Footer with mode-specific help and messages
        let footer_text = if let Some(msg) = sandbox_mode.get_message() {
            msg.to_string()
        } else {
            match sandbox_mode.vim_state().mode {
                crate::models::vim_state::VimMode::Normal => {
                    "hjkl: navigate | i: insert | ::command | /:search | q/@:macro".to_string()
                }
                crate::models::vim_state::VimMode::Insert => {
                    "Type to insert | Esc: normal mode".to_string()
                }
                crate::models::vim_state::VimMode::Visual => {
                    "Visual mode | Esc: normal | d:delete | y:yank".to_string()
                }
                crate::models::vim_state::VimMode::Command => {
                    let cmd = &sandbox_mode.vim_state().command_buffer;
                    format!(":{} | Enter: execute | Esc: cancel", cmd)
                }
                crate::models::vim_state::VimMode::Search => {
                    let pattern = &sandbox_mode.vim_state().search_state.pattern;
                    format!("/{} | Enter: search | Esc: cancel", pattern)
                }
            }
        };

        let footer = Paragraph::new(footer_text).block(Block::default().borders(Borders::ALL));
        frame.render_widget(footer, main_layout[3]);
    }

    fn centered_rect(
        percent_x: u16,
        percent_y: u16,
        r: ratatui::layout::Rect,
    ) -> ratatui::layout::Rect {
        use ratatui::layout::{Constraint, Direction, Layout};
        let popup_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ])
            .split(r);

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ])
            .split(popup_layout[1])[1]
    }

    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> anyhow::Result<()> {
        use crossterm::event::KeyCode;

        match &mut self.current_mode {
            AppMode::LessonSelection(selection) => {
                match key.code {
                    KeyCode::Char('q') => self.should_quit = true,
                    KeyCode::Char('s') => {
                        // Show stats
                        self.current_mode = AppMode::Stats(StatsView::new(&self.stats_manager));
                    }
                    KeyCode::Char('b') => {
                        // Open sandbox mode
                        if let Ok(sandbox) = SandboxMode::new() {
                            self.current_mode = AppMode::Sandbox(sandbox);
                        }
                    }
                    KeyCode::Down => selection.next(),
                    KeyCode::Up => selection.previous(),
                    KeyCode::Enter => {
                        if let Some(lesson) = selection.selected_lesson() {
                            // Switch to appropriate mode based on lesson category
                            let lesson_clone = lesson.clone();
                            match lesson.category {
                                LessonCategory::VimNavigation
                                | LessonCategory::VimEditing
                                | LessonCategory::VimTextObjects
                                | LessonCategory::VimAdvanced => {
                                    self.current_mode =
                                        AppMode::Vim(VimLessonMode::new(lesson_clone));
                                }
                                _ => {
                                    self.current_mode =
                                        AppMode::Qwerty(QwertyMode::new(lesson_clone));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            AppMode::Qwerty(qwerty_mode) => {
                match key.code {
                    KeyCode::Char(c) if !qwerty_mode.is_complete() => {
                        qwerty_mode.handle_input(c);
                    }
                    KeyCode::Backspace => {
                        qwerty_mode.handle_backspace();
                    }
                    KeyCode::Enter if qwerty_mode.is_complete() => {
                        if !qwerty_mode.next_exercise() {
                            // Lesson complete, record session and go back to selection
                            let wpm = qwerty_mode.calculate_wpm();
                            let accuracy = qwerty_mode.calculate_accuracy();
                            let progress = qwerty_mode.get_progress();
                            let lesson_title = qwerty_mode.get_lesson_title().to_string();
                            let user_input_len = qwerty_mode.get_user_input().len();
                            let start_time = qwerty_mode.get_start_time();
                            let errors: Vec<char> = qwerty_mode.get_error_chars();

                            let session = Session {
                                id: uuid::Uuid::new_v4().to_string(),
                                date: chrono::Utc::now(),
                                duration_seconds: start_time
                                    .map(|t| t.elapsed().as_secs() as u32)
                                    .unwrap_or(0),
                                lesson_id: "qwerty_lesson".to_string(),
                                lesson_title,
                                exercises_completed: progress.0 as u32,
                                exercises_total: progress.1 as u32,
                                wpm_avg: wpm,
                                wpm_max: wpm,
                                accuracy_avg: accuracy,
                                total_characters: user_input_len,
                                errors: errors
                                    .iter()
                                    .map(|&c| crate::models::KeyError {
                                        position: 0,
                                        expected: ' ',
                                        pressed: c,
                                        timestamp: chrono::Utc::now(),
                                        context: "Exercise".to_string(),
                                    })
                                    .collect(),
                            };
                            self.stats_manager.record_session(session);

                            let lessons: Vec<Lesson> = self
                                .lesson_manager
                                .get_all_lessons()
                                .iter()
                                .map(|l| (*l).clone())
                                .collect();
                            self.current_mode =
                                AppMode::LessonSelection(LessonSelection::new(lessons));
                        }
                    }
                    KeyCode::Char('r') if qwerty_mode.is_complete() => {
                        qwerty_mode.reset_current_exercise();
                    }
                    KeyCode::Esc => {
                        let lessons: Vec<Lesson> = self
                            .lesson_manager
                            .get_all_lessons()
                            .iter()
                            .map(|l| (*l).clone())
                            .collect();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    _ => {}
                }
            }
            AppMode::Vim(vim_mode) => {
                match vim_mode.handle_key_event(key) {
                    VimAction::Continue => {}
                    VimAction::ExerciseComplete => {
                        // Just wait for Enter to be pressed
                    }
                    VimAction::LessonComplete => {
                        // Record session and go back
                        let lessons: Vec<Lesson> = self
                            .lesson_manager
                            .get_all_lessons()
                            .iter()
                            .map(|l| (*l).clone())
                            .collect();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    VimAction::BackToMenu => {
                        let lessons: Vec<Lesson> = self
                            .lesson_manager
                            .get_all_lessons()
                            .iter()
                            .map(|l| (*l).clone())
                            .collect();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                }
            }
            AppMode::Stats(_) => match key.code {
                KeyCode::Esc => {
                    let lessons: Vec<Lesson> = self
                        .lesson_manager
                        .get_all_lessons()
                        .iter()
                        .map(|l| (*l).clone())
                        .collect();
                    self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                }
                _ => {}
            },
            AppMode::Sandbox(sandbox_mode) => {
                match sandbox_mode.handle_key_event(key) {
                    SandboxAction::Continue => {
                        // Process macro playback if needed
                        if sandbox_mode.should_process_macro() {
                            let action = sandbox_mode.process_macro_playback();
                            if action == SandboxAction::BackToMenu {
                                let lessons: Vec<Lesson> = self
                                    .lesson_manager
                                    .get_all_lessons()
                                    .iter()
                                    .map(|l| (*l).clone())
                                    .collect();
                                self.current_mode =
                                    AppMode::LessonSelection(LessonSelection::new(lessons));
                            }
                        }
                    }
                    SandboxAction::BackToMenu => {
                        let lessons: Vec<Lesson> = self
                            .lesson_manager
                            .get_all_lessons()
                            .iter()
                            .map(|l| (*l).clone())
                            .collect();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    SandboxAction::OpenFileDialog => {
                        let _ = sandbox_mode.open_file_dialog();
                    }
                    SandboxAction::SaveFile => {
                        if let Err(e) = sandbox_mode.save_file() {
                            eprintln!("Failed to save file: {}", e);
                        }
                    }
                    SandboxAction::ToggleModified => {
                        // Handled internally
                    }
                }
            }
        }
        Ok(())
    }
}
