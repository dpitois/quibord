use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io;

use crate::models::{LessonManager, Lesson};
use crate::modes::LessonSelection;

pub struct App {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    should_quit: bool,
    lesson_manager: LessonManager,
    current_mode: AppMode,
    highlight_key: Option<char>,
    recent_errors: Vec<char>,
}

pub enum AppMode {
    Dashboard,
    LessonSelection(LessonSelection),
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
            highlight_key: Some('q'),
            recent_errors: Vec::new(),
        })
    }
    
    pub fn run(&mut self) -> anyhow::Result<()> {
        while !self.should_quit {
            self.terminal.draw(|f| {
                match &self.current_mode {
                    AppMode::LessonSelection(selection) => {
                        selection.render(f, f.size());
                    }
                    AppMode::Dashboard => {
                        let highlight = self.highlight_key;
                        let errors = self.recent_errors.clone();
                        crate::ui::render(f, highlight, errors);
                    }
                }
            })?;
            
            if let Event::Key(key) = event::read()? {
                self.handle_key(key.code)?;
            }
        }
        Ok(())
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
                            println!("\nSelected lesson: {} - {}", lesson.id, lesson.title);
                            // TODO: Switch to lesson mode
                        }
                    }
                    _ => {}
                }
            }
            AppMode::Dashboard => {
                match code {
                    KeyCode::Char('q') => self.should_quit = true,
                    KeyCode::Char(c) => self.handle_typing(c),
                    _ => {}
                }
            }
        }
        Ok(())
    }
    
    fn handle_typing(&mut self, c: char) {
        if let Some(current) = self.highlight_key {
            self.highlight_key = match current {
                'q' => Some('w'),
                'w' => Some('e'),
                'e' => Some('r'),
                'r' => Some('t'),
                _ => Some('q'),
            };
            
            if c == 'x' {
                self.recent_errors.push(c);
                if self.recent_errors.len() > 5 {
                    self.recent_errors.remove(0);
                }
            }
        }
    }
}
