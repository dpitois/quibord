use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::models::stats::UserProgress;
use crate::stats_manager::StatsManager;

pub struct StatsView {
    progress: UserProgress,
}

impl StatsView {
    pub fn new(stats_manager: &StatsManager) -> Self {
        Self {
            progress: stats_manager.get_progress().clone(),
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5), // Overview
                Constraint::Min(10),   // Detailed stats
                Constraint::Length(3), // Footer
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
            "Sessions: {} | Total Time: {}h {}m | Streak: {} days | Best: {} days\n\
             Lessons Completed: {} | Characters Typed: {}",
            stats.total_sessions,
            stats.total_time_minutes / 60,
            stats.total_time_minutes % 60,
            self.progress.streak_days,
            self.progress.best_streak,
            stats.total_lessons_completed,
            stats.total_characters_typed
        );

        let paragraph =
            Paragraph::new(text).block(Block::default().title("Overview").borders(Borders::ALL));
        frame.render_widget(paragraph, area);
    }

    fn render_qwerty_stats(&self, frame: &mut Frame, area: Rect) {
        let stats = &self.progress.global_stats;

        let text = format!(
            "QWERTY Progress\n\
             \n\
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
        use crate::stats_manager::StatsManager;
        let stats_manager = StatsManager::new().unwrap_or_else(|_| panic!("Failed to load stats"));
        let problematic = stats_manager.get_problematic_keys(10);

        let mut text = Text::from("Problematic Keys:\n");
        for key_stat in &problematic {
            let error_rate = (key_stat.error_count as f64 / key_stat.total_presses as f64) * 100.0;
            let line = Line::from(vec![
                Span::raw(format!("'{}': ", key_stat.key)),
                Span::styled(
                    format!("{:.1}% errors", error_rate),
                    Style::default().fg(if error_rate > 20.0 {
                        Color::Red
                    } else {
                        Color::Yellow
                    }),
                ),
            ]);
            text.lines.push(line);
        }

        if problematic.is_empty() {
            text.lines
                .push(Line::from("No problematic keys yet - keep practicing!"));
        }

        let paragraph = Paragraph::new(text).block(
            Block::default()
                .title("Error Heatmap")
                .borders(Borders::ALL),
        );
        frame.render_widget(paragraph, area);
    }
}
