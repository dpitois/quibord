//! Application constants
//!
//! This module contains all the constants used throughout the application
//! for configuration limits, performance tuning, and UI defaults.

#![allow(dead_code)]

/// Maximum number of sessions to keep in history
pub const MAX_SESSION_HISTORY: usize = 1000;

/// Default target WPM (Words Per Minute) for typing exercises
pub const DEFAULT_TARGET_WPM: u32 = 60;

/// Minimum accuracy threshold to pass a lesson (percentage)
pub const MIN_ACCURACY_THRESHOLD: f32 = 95.0;

/// Animation duration in milliseconds for UI transitions
pub const ANIMATION_DURATION_MS: u64 = 200;

/// WPM calculation: characters per word (standard average)
pub const CHARS_PER_WORD: f64 = 5.0;

/// Minimum time in seconds before WPM is calculated
pub const MIN_WPM_CALCULATION_TIME_SECS: f64 = 1.0;

/// Debounce time in milliseconds for WPM updates
pub const WPM_UPDATE_DEBOUNCE_MS: u128 = 500;

/// Cache duration in milliseconds for rendered widgets
pub const WIDGET_CACHE_DURATION_MS: u64 = 100;

/// Maximum length of a macro recording
pub const MAX_MACRO_LENGTH: usize = 1000;

/// Number of registers available in Vim mode
pub const VIM_REGISTER_COUNT: usize = 26; // a-z

/// Maximum undo history size
pub const MAX_UNDO_HISTORY: usize = 100;

/// Maximum redo history size  
pub const MAX_REDO_HISTORY: usize = 100;

/// Toast notification duration in seconds
pub const TOAST_DURATION_SECS: u64 = 3;

/// Maximum file size for sandbox mode (in bytes)
pub const MAX_SANDBOX_FILE_SIZE: usize = 1024 * 1024; // 1MB

/// Config file name
pub const CONFIG_FILE_NAME: &str = "config.toml";

/// Default config directory name
pub const CONFIG_DIR_NAME: &str = "azerty-trainer";

/// Stats file name
pub const STATS_FILE_NAME: &str = "stats.json";

/// Lessons directory name
pub const LESSONS_DIR_NAME: &str = "lessons";

/// QWERTY lessons subdirectory
pub const QWERTY_LESSONS_SUBDIR: &str = "qwerty";

/// Vim lessons subdirectory
pub const VIM_LESSONS_SUBDIR: &str = "vim";

/// Default application tick rate (FPS target)
pub const DEFAULT_TICK_RATE: u64 = 60;

/// Milliseconds per frame at 60 FPS
pub const MS_PER_FRAME: f64 = 1000.0 / 60.0;

/// Maximum key errors to display
pub const MAX_DISPLAYED_ERRORS: usize = 5;

/// Keyboard widget height in terminal rows
pub const KEYBOARD_WIDGET_HEIGHT: u16 = 12;

/// Header height in terminal rows
pub const HEADER_HEIGHT: u16 = 3;

/// Footer height in terminal rows
pub const FOOTER_HEIGHT: u16 = 3;

/// Minimum terminal width required
pub const MIN_TERMINAL_WIDTH: u16 = 80;

/// Minimum terminal height required
pub const MIN_TERMINAL_HEIGHT: u16 = 24;
