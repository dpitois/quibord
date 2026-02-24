use anyhow::{Context, Result};
use chrono::Utc;
use std::fs;
use std::path::PathBuf;
use std::collections::{HashMap, HashSet};

use crate::models::stats::{CurrentLevel, GlobalStats, KeyStat, Session, UserProgress};

pub struct LessonSummary {
    pub completion_count: usize,
    pub best_wpm: f64,
    pub best_accuracy: f64,
}

pub struct StatsManager {
    progress: UserProgress,
    data_path: PathBuf,
}

impl StatsManager {
    pub fn new() -> Result<Self> {
        // Always use the local data directory next to the executable
        let data_path = PathBuf::from("data/stats/progress.json");

        // Ensure parent directory exists
        if let Some(parent) = data_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let progress = if data_path.exists() {
            Self::load_progress(&data_path)?
        } else {
            Self::create_default_progress()
        };

        Ok(Self {
            progress,
            data_path,
        })
    }

    fn load_progress(path: &PathBuf) -> Result<UserProgress> {
        let content = fs::read_to_string(path)?;
        let progress: UserProgress = serde_json::from_str(&content)?;
        Ok(progress)
    }

    fn create_default_progress() -> UserProgress {
        let now = Utc::now();
        UserProgress {
            user_id: uuid::Uuid::new_v4().to_string(),
            created_at: now,
            last_session: now,
            current_level: CurrentLevel {
                qwerty_level: 1,
                vim_level: 1,
                combined_level: 1,
                vim_intro_complete: false,
            },
            sessions: Vec::new(),
            global_stats: GlobalStats::default(),
            streak_days: 0,
            best_streak: 0,
        }
    }

    pub fn save(&self) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.progress)?;
        fs::write(&self.data_path, json)?;
        Ok(())
    }

    pub fn record_session(&mut self, session: Session) {
        // Mettre à jour la streak
        self.update_streak(&session.date);

        // Mettre à jour les stats globales
        self.update_global_stats(&session);

        // Ajouter la session
        self.progress.sessions.push(session);
        self.progress.last_session = Utc::now();

        // Sauvegarder
        let _ = self.save();
    }

    fn update_streak(&mut self, _session_date: &chrono::DateTime<Utc>) {
        let today = Utc::now().date_naive();
        let last_date = self.progress.last_session.date_naive();

        if last_date == today {
            // Même jour, pas de changement
        } else if last_date.succ_opt() == Some(today) {
            // Jour consécutif
            self.progress.streak_days += 1;
            if self.progress.streak_days > self.progress.best_streak {
                self.progress.best_streak = self.progress.streak_days;
            }
        } else {
            // Streak brisée
            self.progress.streak_days = 1;
        }
    }

    fn update_global_stats(&mut self, session: &Session) {
        let stats = &mut self.progress.global_stats;

        stats.total_sessions += 1;
        stats.total_time_minutes += session.duration_seconds / 60;
        stats.total_exercises_completed += session.exercises_completed;
        stats.total_characters_typed += session.total_characters;

        // Mise à jour WPM
        if session.wpm_max > stats.qwerty_wpm_best {
            stats.qwerty_wpm_best = session.wpm_max;
        }

        // Calcul moyenne pondérée pour current
        let total_chars = stats.total_characters_typed as f64;
        if total_chars > 0.0 {
            stats.qwerty_wpm_current = (stats.qwerty_wpm_current
                * (total_chars - session.total_characters as f64)
                + session.wpm_avg * session.total_characters as f64)
                / total_chars;
        }

        // Mise à jour accuracy
        if session.accuracy_avg > stats.accuracy_best {
            stats.accuracy_best = session.accuracy_avg;
        }

        // Calcul accuracy moyenne
        let total_sessions = stats.total_sessions as f64;
        if total_sessions > 0.0 {
            stats.accuracy_current = (stats.accuracy_current * (total_sessions - 1.0)
                + session.accuracy_avg)
                / total_sessions;
        }

        // Mise à jour des touches problématiques
        self.update_problematic_keys(session);
    }

    fn update_problematic_keys(&mut self, session: &Session) {
        let stats = &mut self.progress.global_stats;

        // Créer une map temporaire pour les erreurs de cette session
        let mut session_errors: HashMap<char, (u32, u32)> = HashMap::new();

        for error in &session.errors {
            let entry = session_errors.entry(error.expected).or_insert((0, 0));
            entry.0 += 1; // error_count
            entry.1 += 1; // total_presses (on compte aussi les erreurs comme presses)
        }

        // Mettre à jour les stats globales des touches
        for (key, (errors, presses)) in session_errors {
            if let Some(existing) = stats.problematic_keys.iter_mut().find(|k| k.key == key) {
                existing.error_count += errors;
                existing.total_presses += presses;
                existing.accuracy =
                    1.0 - (existing.error_count as f64 / existing.total_presses as f64);
            } else {
                stats.problematic_keys.push(KeyStat {
                    key,
                    error_count: errors,
                    total_presses: presses,
                    accuracy: 1.0 - (errors as f64 / presses as f64),
                });
            }
        }
    }

    pub fn get_progress(&self) -> &UserProgress {
        &self.progress
    }

    pub fn get_completed_qwerty_levels(&self) -> u32 {
        let mut completed = std::collections::HashSet::new();
        for session in &self.progress.sessions {
            if session.is_qwerty_lesson() && session.lesson_id != "qwerty_lesson" {
                completed.insert(&session.lesson_id);
            }
        }
        completed.len() as u32
    }

    pub fn get_completed_vim_levels(&self) -> u32 {
        let mut completed = std::collections::HashSet::new();
        for session in &self.progress.sessions {
            if session.is_vim_lesson() {
                completed.insert(&session.lesson_id);
            }
        }
        completed.len() as u32
    }

    pub fn get_completed_combined_levels(&self) -> u32 {
        let mut completed = std::collections::HashSet::new();
        for session in &self.progress.sessions {
            if session.lesson_id.starts_with("combined") {
                completed.insert(&session.lesson_id);
            }
        }
        completed.len() as u32
    }

    pub fn get_last_7_days_activity(&self) -> Vec<(String, u64)> {
        let mut activity = Vec::new();
        let today = Utc::now().date_naive();

        for i in (0..7).rev() {
            let date = today - chrono::Duration::try_days(i).unwrap_or(chrono::Duration::zero());
            let duration: u32 = self
                .progress
                .sessions
                .iter()
                .filter(|s| s.date.date_naive() == date)
                .map(|s| s.duration_seconds)
                .sum();

            activity.push((date.format("%a").to_string(), (duration / 60) as u64));
        }
        activity
    }

    pub fn get_error_rates_map(&self) -> HashMap<char, f64> {
        let mut map = HashMap::new();
        for key_stat in &self.progress.global_stats.problematic_keys {
            if key_stat.total_presses > 0 {
                let rate = key_stat.error_count as f64 / key_stat.total_presses as f64;
                map.insert(key_stat.key, rate);
            }
        }
        map
    }

    pub fn get_lesson_summary(&self, lesson_id: &str) -> LessonSummary {
        let sessions: Vec<&Session> = self.progress.sessions.iter()
            .filter(|s| s.lesson_id == lesson_id)
            .collect();
            
        let mut best_wpm = 0.0;
        let mut best_accuracy = 0.0;
        
        for s in &sessions {
            if s.wpm_max > best_wpm { best_wpm = s.wpm_max; }
            if s.accuracy_avg > best_accuracy { best_accuracy = s.accuracy_avg; }
        }
            
        LessonSummary {
            completion_count: sessions.len(),
            best_wpm,
            best_accuracy,
        }
    }
}
