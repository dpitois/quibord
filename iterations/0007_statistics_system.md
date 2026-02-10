# Itération 0007: Système de Statistiques

## 📋 Objectifs

Implémenter le système complet de statistiques :
- Tracking des sessions en temps réel
- Persistance des données (JSON)
- Calcul des métriques globales
- Visualisation des progrès
- Détection des touches problématiques

## 🎯 Livrable

Un système de stats qui :
- Enregistre chaque session de pratique
- Sauvegarde les progrès entre sessions
- Affiche des statistiques détaillées
- Montre une heatmap des erreurs
- Calcule les streaks quotidiens

## ✅ Tâches Techniques

### 1. Définir les structures de stats
```rust
// src/models/stats.rs
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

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
    pub vim_intro_complete: bool,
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
```

### 2. Créer le StatsManager
```rust
// src/stats_manager.rs
use std::fs;
use std::path::PathBuf;
use anyhow::{Context, Result};
use directories::ProjectDirs;

pub struct StatsManager {
    progress: UserProgress,
    data_path: PathBuf,
}

impl StatsManager {
    pub fn new() -> Result<Self> {
        let proj_dirs = ProjectDirs::from("com", "azerty-trainer", "azerty-trainer")
            .context("Could not determine project directories")?;
        
        let data_dir = proj_dirs.data_dir();
        fs::create_dir_all(data_dir)?;
        
        let data_path = data_dir.join("progress.json");
        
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
                vim_level: 11,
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
    
    fn update_streak(&mut self, session_date: &DateTime<Utc>) {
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
            stats.qwerty_wpm_current = 
                (stats.qwerty_wpm_current * (total_chars - session.total_characters as f64) 
                + session.wpm_avg * session.total_characters as f64) / total_chars;
        }
    }
    
    pub fn get_progress(&self) -> &UserProgress {
        &self.progress
    }
    
    pub fn get_problematic_keys(&self, top_n: usize) -> Vec<&KeyStat> {
        let mut keys: Vec<_> = self.progress.global_stats.problematic_keys.iter()
            .filter(|k| k.total_presses > 10) // Minimum d'échantillon
            .collect();
        
        keys.sort_by(|a, b| {
            let a_rate = a.error_count as f64 / a.total_presses as f64;
            let b_rate = b.error_count as f64 / b.total_presses as f64;
            b_rate.partial_cmp(&a_rate).unwrap()
        });
        
        keys.into_iter().take(top_n).collect()
    }
}
```

### 3. Créer la vue des statistiques
```rust
// src/modes/stats_view.rs
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, BarChart, Sparkline},
    Frame,
};

pub struct StatsView {
    progress: UserProgress,
}

impl StatsView {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5),   // Overview
                Constraint::Min(10),     // Detailed stats
                Constraint::Length(3),   // Footer
            ])
            .split(area);
        
        // Overview
        self.render_overview(frame, main_layout[0]);
        
        // Detailed stats (2 columns)
        let detail_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(main_layout[1]);
        
        self.render_qwerty_stats(frame, detail_layout[0]);
        self.render_error_heatmap(frame, detail_layout[1]);
        
        // Footer
        let footer = Paragraph::new("Press Esc to return to menu")
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(footer, main_layout[2]);
    }
    
    fn render_overview(&self, frame: &mut Frame, area: Rect) {
        let stats = &self.progress.global_stats;
        
        let text = format!(
            "Sessions: {} | Total Time: {}h {}m | Streak: 🔥 {} days | Best: {} days\n\
             Lessons Completed: {} | Characters Typed: {}",
            stats.total_sessions,
            stats.total_time_minutes / 60,
            stats.total_time_minutes % 60,
            self.progress.streak_days,
            self.progress.best_streak,
            stats.total_lessons_completed,
            stats.total_characters_typed
        );
        
        let paragraph = Paragraph::new(text)
            .block(Block::default().title("Overview").borders(Borders::ALL));
        frame.render_widget(paragraph, area);
    }
    
    fn render_qwerty_stats(&self, frame: &mut Frame, area: Rect) {
        let stats = &self.progress.global_stats;
        
        let text = format!(
            "QWERTY Progress\n\
             ───────────────\n\
             Current WPM: {:.1}\n\
             Best WPM: {:.1}\n\
             Current Accuracy: {:.1}%\n\
             Best Accuracy: {:.1}%",
            stats.qwerty_wpm_current,
            stats.qwerty_wpm_best,
            stats.accuracy_current,
            stats.accuracy_best
        );
        
        let paragraph = Paragraph::new(text)
            .block(Block::default().title("QWERTY Stats").borders(Borders::ALL));
        frame.render_widget(paragraph, area);
    }
    
    fn render_error_heatmap(&self, frame: &mut Frame, area: Rect) {
        let problematic = self.get_problematic_keys(10);
        
        let mut text = Text::from("Problematic Keys:\n");
        for key_stat in problematic {
            let error_rate = (key_stat.error_count as f64 / key_stat.total_presses as f64) * 100.0;
            let line = Line::from(vec![
                Span::raw(format!("'{}': ", key_stat.key)),
                Span::styled(
                    format!("{:.1}% errors", error_rate),
                    Style::default().fg(if error_rate > 20.0 { Color::Red } else { Color::Yellow })
                ),
            ]);
            text.lines.push(line);
        }
        
        let paragraph = Paragraph::new(text)
            .block(Block::default().title("Error Heatmap").borders(Borders::ALL));
        frame.render_widget(paragraph, area);
    }
}
```

### 4. Intégrer dans le QwertyMode
```rust
// Dans qwerty_mode.rs
pub fn complete_exercise(&mut self) -> Session {
    let duration = self.start_time.map(|t| t.elapsed().as_secs() as u32).unwrap_or(0);
    
    Session {
        id: uuid::Uuid::new_v4().to_string(),
        date: Utc::now(),
        duration_seconds: duration,
        lesson_id: self.lesson.id.clone(),
        lesson_title: self.lesson.title.clone(),
        exercises_completed: self.current_exercise_idx as u32 + 1,
        exercises_total: self.lesson.exercises.len() as u32,
        wpm_avg: self.calculate_wpm(),
        wpm_max: self.calculate_wpm(), // TODO: track max
        accuracy_avg: self.calculate_accuracy(),
        total_characters: self.user_input.len(),
        errors: self.errors.iter().map(|e| KeyError {
            position: e.position,
            expected: e.expected,
            pressed: e.pressed,
            timestamp: Utc::now(),
            context: format!("Exercise: {}", self.current_exercise().id),
        }).collect(),
    }
}
```

## 🎓 Critères d'Acceptation

- [x] Les sessions sont enregistrées après chaque exercice
- [x] Les données persistent dans un fichier JSON
- [x] Le WPM global est calculé et mis à jour
- [x] La précision moyenne est trackée
- [x] Les touches problématiques sont identifiées
- [x] La streak quotidienne est calculée
- [x] L'écran de stats affiche toutes les métriques
- [x] Les stats s'affichent immédiatement après une session
- [x] L'historique des sessions est consultable
- [x] La heatmap montre les touches avec le plus d'erreurs

**✅ Itération validée le 10/02/2026**

## 📚 Ressources

- [Serde JSON](https://docs.serde.rs/serde_json/)
- [Directories Crate](https://docs.rs/directories/latest/directories/)
- [Chrono Documentation](https://docs.rs/chrono/latest/chrono/)

## 📝 Notes pour le Développeur

**Temps estimé:** 4-5 heures

**Emplacement des données:**
- Linux: `~/.local/share/azerty-trainer/`
- macOS: `~/Library/Application Support/com.azerty-trainer.azerty-trainer/`
- Windows: `%APPDATA%\azerty-trainer\azerty-trainer\`

**Performance:**
- Sauvegarder après chaque session (pas à chaque touche)
- Utiliser `serde_json::to_string_pretty` pour le debug
- Compresser l'historique si > 1000 sessions

**Debugging:**
```bash
# Voir le fichier de progression
cat ~/.local/share/azerty-trainer/progress.json | jq
```

**Prochaine étape:** Mode Vim introduction (hjkl navigation).
