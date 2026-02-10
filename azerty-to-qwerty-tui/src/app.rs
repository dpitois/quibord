use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io;

pub struct App {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    should_quit: bool,
    highlight_key: Option<char>,
    recent_errors: Vec<char>,
}

impl App {
    pub fn new() -> io::Result<Self> {
        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;
        
        Ok(Self {
            terminal,
            should_quit: false,
            highlight_key: Some('q'), // Default highlight 'q' for demo
            recent_errors: Vec::new(),
        })
    }
    
    pub fn run(&mut self) -> io::Result<()> {
        while !self.should_quit {
            let highlight = self.highlight_key;
            let errors = self.recent_errors.clone();
            
            self.terminal.draw(|f| {
                crate::ui::render(f, highlight, errors);
            })?;
            
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => self.should_quit = true,
                    KeyCode::Char(c) => self.handle_typing(c),
                    _ => {}
                }
            }
        }
        Ok(())
    }
    
    fn handle_typing(&mut self, c: char) {
        // Demo: cycle through some keys
        if let Some(current) = self.highlight_key {
            self.highlight_key = match current {
                'q' => Some('w'),
                'w' => Some('e'),
                'e' => Some('r'),
                'r' => Some('t'),
                _ => Some('q'),
            };
            
            // Simulate error if typing 'x'
            if c == 'x' {
                self.recent_errors.push(c);
                if self.recent_errors.len() > 5 {
                    self.recent_errors.remove(0);
                }
            }
        }
    }
}
