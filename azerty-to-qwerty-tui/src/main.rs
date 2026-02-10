mod app;
mod models;
mod modes;
mod stats_manager;
mod terminal;
mod ui;

use anyhow::Result;
use std::panic;

fn main() -> Result<()> {
    // Set up panic hook to ensure terminal cleanup
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = terminal::Terminal::cleanup();
        original_hook(info);
    }));

    terminal::Terminal::init()?;
    
    let mut app = app::App::new()?;
    let result = app.run();
    
    terminal::Terminal::cleanup()?;
    result?;
    
    Ok(())
}
