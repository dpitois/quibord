use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io;

use crate::models::{LessonManager, Lesson};
use crate::modes::{LessonSelection, QwertyMode};
use crate::ui::widgets::{KeyboardWidget, TypingArea};

pub struct App {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    should_quit: bool,
    lesson_manager: LessonManager,
    current_mode: AppMode,
}

pub enum AppMode {
    LessonSelection(LessonSelection),
    Qwerty(QwertyMode),
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;
        
        let mut lesson_manager = LessonManager::new();
        lesson_manager.load_from_directory("data/lessons")?;
        
        // Create lesson selection with cloned lessons
        let lessons: Vec<Lesson> = lesson_manager.get_all_lessons()
            .iter()
            .map(|l| (*l).clone())
            .collect();
        
        Ok(Self {
            terminal,
            should_quit: false,
            lesson_manager,
            current_mode: AppMode::LessonSelection(LessonSelection::new(lessons)),
        })
    }
    
    pub fn run(&mut self) -> anyhow::Result<()> {
        while !self.should_quit {
            self.terminal.draw(|f| {
                match &self.current_mode {
                    AppMode::LessonSelection(selection) => {
                        selection.render(f, f.size());
                    }
                    AppMode::Qwerty(qwerty_mode) => {
                        Self::render_qwerty_mode(f, qwerty_mode);
                    }
                }
            })?;
            
            if let Event::Key(key) = event::read()? {
                self.handle_key(key.code)?;
            }
        }
        Ok(())
    }
    
    fn render_qwerty_mode(frame: &mut ratatui::Frame, qwerty_mode: &QwertyMode) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),   // Header avec stats
                Constraint::Min(5),      // Texte à taper
                Constraint::Length(12),  // Clavier
                Constraint::Length(3),   // Footer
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
        
        let header = Paragraph::new(header_text)
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(header, main_layout[0]);
        
        // Zone de texte
        let exercise = qwerty_mode.current_exercise();
        let text_block = Block::default()
            .title("Type this text")
            .borders(Borders::ALL);
        let text_area = text_block.inner(main_layout[1]);
        frame.render_widget(text_block, main_layout[1]);
        
        let typing_area = TypingArea::new(
            &exercise.content,
            qwerty_mode.get_user_input()
        );
        frame.render_widget(typing_area, text_area);
        
        // Clavier
        let next_key = qwerty_mode.get_next_key();
        let error_chars = qwerty_mode.get_error_chars();
        
        let keyboard = KeyboardWidget::new()
            .highlight(next_key.unwrap_or(' '))
            .with_errors(error_chars);
        
        let keyboard_block = Block::default()
            .title("Keyboard")
            .borders(Borders::ALL);
        let keyboard_area = keyboard_block.inner(main_layout[2]);
        frame.render_widget(keyboard_block, main_layout[2]);
        frame.render_widget(keyboard, keyboard_area);
        
        // Footer
        let footer_text = if qwerty_mode.is_complete() {
            "Exercise complete! Press Enter for next, R to retry, Esc to menu"
        } else {
            "Type the text above | Esc: Menu | Backspace: Delete"
        };
        
        let footer = Paragraph::new(footer_text)
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(footer, main_layout[3]);
    }
    
    fn handle_key(&mut self, code: KeyCode) -> anyhow::Result<()> {
        match &mut self.current_mode {
            AppMode::LessonSelection(selection) => {
                match code {
                    KeyCode::Char('q') => self.should_quit = true,
                    KeyCode::Down => selection.next(),
                    KeyCode::Up => selection.previous(),
                    KeyCode::Enter => {
                        if let Some(lesson) = selection.selected_lesson() {
                            // Switch to QwertyMode with the selected lesson
                            let lessons: Vec<Lesson> = self.lesson_manager.get_all_lessons()
                                .iter()
                                .map(|l| (*l).clone())
                                .collect();
                            let lesson_clone = lesson.clone();
                            self.current_mode = AppMode::Qwerty(QwertyMode::new(lesson_clone));
                        }
                    }
                    _ => {}
                }
            }
            AppMode::Qwerty(qwerty_mode) => {
                match code {
                    KeyCode::Char(c) if !qwerty_mode.is_complete() => {
                        qwerty_mode.handle_input(c);
                    }
                    KeyCode::Backspace => {
                        qwerty_mode.handle_backspace();
                    }
                    KeyCode::Enter if qwerty_mode.is_complete() => {
                        if !qwerty_mode.next_exercise() {
                            // Lesson complete, go back to selection
                            let lessons: Vec<Lesson> = self.lesson_manager.get_all_lessons()
                                .iter()
                                .map(|l| (*l).clone())
                                .collect();
                            self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                        }
                    }
                    KeyCode::Char('r') if qwerty_mode.is_complete() => {
                        qwerty_mode.reset_current_exercise();
                    }
                    KeyCode::Esc => {
                        // Go back to lesson selection
                        let lessons: Vec<Lesson> = self.lesson_manager.get_all_lessons()
                            .iter()
                            .map(|l| (*l).clone())
                            .collect();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
