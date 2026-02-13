// Models module
pub mod file_dialog;
pub mod lesson;
pub mod lesson_manager;
pub mod macro_recorder;
pub mod search_state;
pub mod stats;
pub mod substitution;
pub mod text_objects;
pub mod vim_command_stats;
pub mod vim_state;
pub mod wpm_tracker;

pub use lesson::{Exercise, Lesson, LessonCategory};
pub use lesson_manager::LessonManager;
pub use stats::{KeyError, Session};
