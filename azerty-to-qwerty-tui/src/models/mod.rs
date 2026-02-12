// Models module
pub mod lesson;
pub mod lesson_manager;
pub mod macro_recorder;
pub mod search_state;
pub mod stats;
pub mod substitution;
pub mod text_objects;
pub mod vim_state;

pub use lesson::{DisplayMode, Exercise, Lesson, LessonCategory};
pub use lesson_manager::LessonManager;
pub use macro_recorder::MacroRecorder;
pub use search_state::SearchState;
pub use stats::{CurrentLevel, DailyStat, GlobalStats, KeyError, KeyStat, Session, UserProgress};
pub use substitution::Substitution;
pub use text_objects::{TextObject, TextObjectRange};
pub use vim_state::{VimMode, VimState};
