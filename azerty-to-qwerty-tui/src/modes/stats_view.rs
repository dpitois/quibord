use std::collections::HashMap;
use crate::config::ThemeColors;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Style, Stylize, Modifier},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, BarChart},
    Frame,
};

use crate::models::stats::UserProgress;
use crate::stats_manager::StatsManager;
use crate::ui::widgets::KeyboardWidget;

pub struct StatsView {
    progress: UserProgress,
    activity: Vec<(String, u64)>,
    error_rates: HashMap<char, f64>,
}

impl StatsView {
    pub fn new(stats_manager: &StatsManager) -> Self {
        Self {
            progress: stats_manager.get_progress().clone(),
            activity: stats_manager.get_last_7_days_activity(),
            error_rates: stats_manager.get_error_rates_map(),
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(5),  // Overview
                Constraint::Min(15),    // Main Stats
                Constraint::Length(3),  // Footer
            ])
            .split(area);

        self.render_overview(frame, main_layout[0], theme);

        let body_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(main_layout[1]);

        // Left column: QWERTY Stats + Activity
        let left_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(body_layout[0]);

        self.render_qwerty_stats(frame, left_layout[0], theme);
        self.render_activity_chart(frame, left_layout[1], theme);

        // Right column: Heatmap Keyboard
        self.render_visual_heatmap(frame, body_layout[1], theme);

        let footer = Paragraph::new("Press Esc to return to menu").block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        ).alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(footer, main_layout[2]);
    }

    fn render_overview(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let stats = &self.progress.global_stats;

        let text = vec![
            Line::from(vec![
                Span::styled("Sessions: ", Style::default().fg(theme.secondary)),
                Span::styled(stats.total_sessions.to_string(), Style::default().fg(theme.highlight).bold()),
                Span::raw(" | "),
                Span::styled("Total Time: ", Style::default().fg(theme.secondary)),
                Span::styled(format!("{}h {}m", stats.total_time_minutes / 60, stats.total_time_minutes % 60), Style::default().fg(theme.highlight).bold()),
                Span::raw(" | "),
                Span::styled("Streak: ", Style::default().fg(theme.secondary)),
                Span::styled(format!("🔥 {} days", self.progress.streak_days), Style::default().fg(theme.warning).bold()),
            ]),
            Line::from(vec![
                Span::styled("Lessons Completed: ", Style::default().fg(theme.secondary)),
                Span::styled(stats.total_lessons_completed.to_string(), Style::default().fg(theme.highlight).bold()),
                Span::raw(" | "),
                Span::styled("Chars Typed: ", Style::default().fg(theme.secondary)),
                Span::styled(stats.total_characters_typed.to_string(), Style::default().fg(theme.highlight).bold()),
            ]),
        ];

        let paragraph = Paragraph::new(text)
            .block(
                Block::default()
                    .title(" Global Overview ")
                    .borders(Borders::ALL)
                    .style(Style::default().fg(theme.foreground)),
            ).alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(paragraph, area);
    }

    fn render_qwerty_stats(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let stats = &self.progress.global_stats;

        let text = vec![
            Line::from(vec![
                Span::styled("Current WPM: ", Style::default().fg(theme.secondary)),
                Span::styled(format!("{:.1}", stats.qwerty_wpm_current), Style::default().fg(theme.success).bold()),
            ]),
            Line::from(vec![
                Span::styled("Best WPM:    ", Style::default().fg(theme.secondary)),
                Span::styled(format!("{:.1}", stats.qwerty_wpm_best), Style::default().fg(theme.highlight).bold()),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Current Acc: ", Style::default().fg(theme.secondary)),
                Span::styled(format!("{:.1}%", stats.accuracy_current), Style::default().fg(theme.success).bold()),
            ]),
            Line::from(vec![
                Span::styled("Best Acc:    ", Style::default().fg(theme.secondary)),
                Span::styled(format!("{:.1}%", stats.accuracy_best), Style::default().fg(theme.highlight).bold()),
            ]),
        ];

        let paragraph = Paragraph::new(text)
            .block(
                Block::default()
                    .title(" QWERTY Performance ")
                    .borders(Borders::ALL)
                    .style(Style::default().fg(theme.foreground)),
            );
        frame.render_widget(paragraph, area);
    }

    fn render_activity_chart(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let data: Vec<(&str, u64)> = self.activity.iter()
            .map(|(d, v)| (d.as_str(), *v))
            .collect();

        let chart = BarChart::default()
            .block(Block::default().title(" Practice Time (mins) - Last 7 Days ").borders(Borders::ALL))
            .data(&data)
            .bar_width(5)
            .bar_gap(2)
            .bar_style(Style::default().fg(theme.accent))
            .value_style(Style::default().fg(theme.background).bg(theme.accent).add_modifier(Modifier::BOLD));

        frame.render_widget(chart, area);
    }

    fn render_visual_heatmap(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let block = Block::default()
            .title(" Error Heatmap (Physical Layout) ")
            .borders(Borders::ALL)
            .style(Style::default().fg(theme.foreground));
        
        let inner_area = block.inner(area);
        frame.render_widget(block, area);

        let keyboard = KeyboardWidget::new()
            .with_heatmap(&self.error_rates)
            .theme_colors(theme);
        
        frame.render_widget(keyboard, inner_area);
    }
}
