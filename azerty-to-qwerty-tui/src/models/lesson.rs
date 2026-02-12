use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Lesson {
    pub id: String,
    pub level: u32,
    pub category: LessonCategory,
    pub title: String,
    pub description: String,
    pub exercises: Vec<Exercise>,
    pub target_wpm: u32,
    pub target_accuracy: f32,
    #[serde(default)]
    pub focus_keys: Vec<char>,
    #[serde(default)]
    pub hints: Vec<String>,
    pub estimated_duration_minutes: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LessonCategory {
    QwertyLetters,
    QwertySymbols,
    QwertyProblematic,
    QwertyWords,
    QwertyCode,
    VimNavigation,
    VimEditing,
    VimTextObjects,
    VimAdvanced,
    Combined,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Exercise {
    pub id: String,
    pub content: String,
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub task: Option<String>,
    #[serde(default)]
    pub expected_final_content: Option<String>,
    #[serde(default)]
    pub target_position: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    #[default]
    TypeToCopy,
    VimNavigation,
    VimCommand,
}
