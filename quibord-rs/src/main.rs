mod app;
mod audio_manager;
mod config;
mod constants;
mod models;
mod modes;
mod stats_manager;
mod terminal;
mod ui;

use anyhow::Result;
use crossterm::{
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use std::io;

#[cfg(unix)]
fn redirect_stderr() {
    use std::fs::File;
    use std::os::unix::io::AsRawFd;
    if let Ok(null_file) = File::create("quibord.log") {
        let fd = null_file.as_raw_fd();
        unsafe {
            libc::dup2(fd, libc::STDERR_FILENO);
        }
    }
}

#[cfg(not(unix))]
fn redirect_stderr() {
    // No-op on non-unix platforms
}

fn main() -> Result<()> {
    // Redirect stderr to avoid library logs (like ALSA) from corrupting the TUI
    redirect_stderr();

    // Initialize terminal
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;

    // Set up panic hook to ensure terminal cleanup
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = io::stdout().execute(LeaveAlternateScreen);
        let _ = disable_raw_mode();
        original_hook(info);
    }));

    let result = run_app();

    // Cleanup terminal
    io::stdout().execute(LeaveAlternateScreen)?;
    disable_raw_mode()?;

    result
}

fn run_app() -> Result<()> {
    let mut app = app::App::new()?;
    app.run()?;
    Ok(())
}
