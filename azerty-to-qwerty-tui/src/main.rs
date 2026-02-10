use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use std::io::{self, Write};
use std::panic;

mod terminal;

fn main() -> Result<()> {
    // Set up panic hook to ensure terminal cleanup
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = terminal::Terminal::cleanup();
        original_hook(info);
    }));

    terminal::Terminal::init()?;
    
    let result = run_app();
    
    terminal::Terminal::cleanup()?;
    result
}

fn run_app() -> Result<()> {
    let mut _size = terminal::Terminal::size()?;
    
    loop {
        // Display instructions
        print!("\rAppuyez sur 'q' pour quitter...");
        io::stdout().flush()?;
        
        match event::read()? {
            Event::Key(key_event) => {
                match key_event.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char(c) => {
                        print!("\rVous avez appuyé sur: {}    ", c);
                        io::stdout().flush()?;
                    }
                    _ => {}
                }
            }
            Event::Resize(new_width, new_height) => {
                _size = (new_width, new_height);
                print!("\rNouvelle taille: {}x{}          ", new_width, new_height);
                io::stdout().flush()?;
            }
            _ => {}
        }
    }
    Ok(())
}
