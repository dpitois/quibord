use serde::{Deserialize, Serialize};

/// Represents a typing lesson with multiple exercises
///
/// Lessons are loaded from TOML files and contain metadata about
/// the lesson (title, description, target WPM) as well as the
/// actual exercises to complete.
///
/// # Example
/// ```
/// let lesson = Lesson {
///     id: "qwerty_level_01".to_string(),
///     level: 1,
///     category: LessonCategory::QwertyLetters,
///     title: "Home Row".to_string(),
///     description: "Learn the home row keys".to_string(),
///     exercises: vec![/* exercises */],
///     target_wpm: 30,
///     target_accuracy: 95.0,
///     focus_keys: vec!['a', 's', 'd', 'f'],
///     hints: vec!["Place fingers on home row".to_string()],
///     estimated_duration_minutes: 5,
/// };
/// ```
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Lesson {
    /// Unique identifier for the lesson (e.g., "qwerty_level_01")
    pub id: String,
    /// Difficulty level (1-28)
    pub level: u32,
    /// Category of the lesson (typing or Vim)
    pub category: LessonCategory,
    /// Human-readable title
    pub title: String,
    /// Detailed description of the lesson
    pub description: String,
    /// List of exercises in this lesson
    pub exercises: Vec<Exercise>,
    /// Target typing speed in Words Per Minute
    pub target_wpm: u32,
    /// Target accuracy percentage (0.0-100.0)
    pub target_accuracy: f32,
    /// Keys that should be focused on in this lesson
    #[serde(default)]
    pub focus_keys: Vec<char>,
    /// Hints to help the user
    #[serde(default)]
    pub hints: Vec<String>,
    /// Estimated time to complete in minutes
    pub estimated_duration_minutes: u32,
}

/// Categories of lessons available in the application
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LessonCategory {
    /// Basic letter typing (home row, top row, etc.)
    QwertyLetters,
    /// Symbol and number typing
    QwertySymbols,
    /// Problematic key combinations
    QwertyProblematic,
    /// Word-level typing exercises
    QwertyWords,
    /// Programming code typing
    QwertyCode,
    /// Vim navigation commands (hjkl, w, b, etc.)
    VimNavigation,
    /// Vim editing commands (x, dd, etc.)
    VimEditing,
    /// Vim text objects (iw, aw, etc.)
    VimTextObjects,
    /// Advanced Vim features
    VimAdvanced,
    /// Combined QWERTY and Vim exercises
    Combined,
}

/// A single exercise within a lesson
///
/// Exercises can be either typing exercises or Vim command exercises.
/// For typing exercises, the user must type the content exactly.
/// For Vim exercises, the user must transform the content using Vim commands.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Exercise {
    /// Unique identifier for the exercise
    pub id: String,
    /// The text content to type or transform
    pub content: String,
    /// How to display and interact with this exercise
    #[serde(default)]
    pub display_mode: DisplayMode,
    /// Optional hint for the exercise
    #[serde(default)]
    pub hint: Option<String>,
    /// Description of the task to perform
    #[serde(default)]
    pub task: Option<String>,
    /// Expected final content after transformation (for Vim exercises)
    #[serde(default)]
    pub expected_final_content: Option<String>,
    /// Target cursor position for navigation exercises
    #[serde(default)]
    pub target_position: Option<(usize, usize)>,
    /// Optimal number of keystrokes to solve (for combined training)
    #[serde(default)]
    pub optimal_keystrokes: Option<u32>,
}

/// Display mode for exercises
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    /// Standard typing - user types the content
    #[default]
    TypeToCopy,
    /// Navigation exercise - move cursor to target position
    VimNavigation,
    /// Command exercise - transform content using Vim commands
    VimCommand,
    /// Combined challenge - refactor code using Vim commands
    RefactorChallenge,
}
