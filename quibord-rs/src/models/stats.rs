use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProgress {
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub last_session: DateTime<Utc>,
    pub current_level: CurrentLevel,
    pub sessions: Vec<Session>,
    pub global_stats: GlobalStats,
    pub streak_days: u32,
    pub best_streak: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentLevel {
    pub qwerty_level: u32,
    pub vim_level: u32,
    #[serde(default = "default_level")]
    pub combined_level: u32,
    pub vim_intro_complete: bool,
}

fn default_level() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub date: DateTime<Utc>,
    pub duration_seconds: u32,
    pub lesson_id: String,
    pub lesson_title: String,
    pub exercises_completed: u32,
    pub exercises_total: u32,
    pub wpm_avg: f64,
    pub wpm_max: f64,
    pub accuracy_avg: f64,
    pub total_characters: usize,
    pub errors: Vec<KeyError>,
}

impl Session {
    pub fn is_qwerty_lesson(&self) -> bool {
        self.lesson_id.starts_with("qwerty") || self.lesson_id == "qwerty_lesson"
    }

    pub fn is_vim_lesson(&self) -> bool {
        self.lesson_id.starts_with("vim")
    }

    pub fn lesson_level(&self) -> u32 {
        // Extract level from lesson_id like "vim_level_11" or "qwerty_level_1"
        self.lesson_id
            .split('_')
            .next_back()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyError {
    pub position: usize,
    pub expected: char,
    pub pressed: char,
    pub timestamp: DateTime<Utc>,
    pub context: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalStats {
    pub total_sessions: u32,
    pub total_time_minutes: u32,
    pub total_lessons_completed: u32,
    pub total_exercises_completed: u32,
    pub total_characters_typed: usize,
    pub qwerty_wpm_best: f64,
    pub qwerty_wpm_current: f64,
    pub accuracy_best: f64,
    pub accuracy_current: f64,
    pub problematic_keys: Vec<KeyStat>,
    pub last_7_days: Vec<DailyStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyStat {
    pub key: char,
    pub error_count: u32,
    pub total_presses: u32,
    pub accuracy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStat {
    pub date: DateTime<Utc>,
    pub sessions_count: u32,
    pub duration_minutes: u32,
    pub avg_wpm: f64,
    pub avg_accuracy: f64,
}
