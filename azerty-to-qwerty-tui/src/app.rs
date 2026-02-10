use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io;

pub struct App {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    should_quit: bool,
}

impl App {
    pub fn new() -> io::Result<Self> {
        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;
        
        Ok(Self {
            terminal,
            should_quit: false,
        })
    }
    
    pub fn run(&mut self) -> io::Result<()> {
        while !self.should_quit {
            self.terminal.draw(|f| {
                crate::ui::render(f);
            })?;
            
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    self.should_quit = true;
                }
            }
        }
        Ok(())
    }
}
