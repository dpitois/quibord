use chrono::{DateTime, Utc};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::config::ThemeColors;
use crate::models::LessonManager;
use crate::stats_manager::StatsManager;

pub struct Dashboard {
    pub selected_card: DashboardCard,
    pub qwerty_progress: ProgressInfo,
    pub vim_progress: ProgressInfo,
    pub global_progress: f32,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum DashboardCard {
    QwertyTraining,
    VimIntroduction,
    CombinedTraining,
    FreePractice,
}

pub struct ProgressInfo {
    pub current_level: u32,
    pub total_levels: u32,
    pub progress_percent: f32,
    pub last_accessed: Option<DateTime<Utc>>,
}

impl Dashboard {
    pub fn new(stats_manager: &StatsManager, lesson_manager: &LessonManager) -> Self {
        let qwerty_progress = Self::calculate_qwerty_progress(stats_manager, lesson_manager);
        let vim_progress = Self::calculate_vim_progress(stats_manager, lesson_manager);
        let global_progress =
            (qwerty_progress.progress_percent + vim_progress.progress_percent) / 2.0;

        Self {
            selected_card: DashboardCard::QwertyTraining,
            qwerty_progress,
            vim_progress,
            global_progress,
        }
    }

    fn calculate_qwerty_progress(stats: &StatsManager, lessons: &LessonManager) -> ProgressInfo {
        let qwerty_lessons = lessons.get_qwerty_lessons();
        let total = qwerty_lessons.len() as u32;

        let completed = stats.get_completed_qwerty_levels();
        let percent = if total > 0 {
            (completed as f32 / total as f32) * 100.0
        } else {
            0.0
        };

        ProgressInfo {
            current_level: completed + 1,
            total_levels: total,
            progress_percent: percent,
            last_accessed: stats.get_last_qwerty_session(),
        }
    }

    fn calculate_vim_progress(stats: &StatsManager, lessons: &LessonManager) -> ProgressInfo {
        let vim_lessons = lessons.get_vim_lessons();
        let total = vim_lessons.len() as u32;

        let completed = stats.get_completed_vim_levels();
        let percent = if total > 0 {
            (completed as f32 / total as f32) * 100.0
        } else {
            0.0
        };

        ProgressInfo {
            current_level: completed + 1,
            total_levels: total,
            progress_percent: percent,
            last_accessed: stats.get_last_vim_session(),
        }
    }

    pub fn move_up(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::QwertyTraining,
            DashboardCard::VimIntroduction => DashboardCard::VimIntroduction,
            DashboardCard::CombinedTraining => DashboardCard::QwertyTraining,
            DashboardCard::FreePractice => DashboardCard::VimIntroduction,
        };
    }

    pub fn move_down(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::CombinedTraining,
            DashboardCard::VimIntroduction => DashboardCard::FreePractice,
            DashboardCard::CombinedTraining => DashboardCard::CombinedTraining,
            DashboardCard::FreePractice => DashboardCard::FreePractice,
        };
    }

    pub fn move_left(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::QwertyTraining,
            DashboardCard::VimIntroduction => DashboardCard::QwertyTraining,
            DashboardCard::CombinedTraining => DashboardCard::CombinedTraining,
            DashboardCard::FreePractice => DashboardCard::CombinedTraining,
        };
    }

    pub fn move_right(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::VimIntroduction,
            DashboardCard::VimIntroduction => DashboardCard::VimIntroduction,
            DashboardCard::CombinedTraining => DashboardCard::FreePractice,
            DashboardCard::FreePractice => DashboardCard::FreePractice,
        };
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Length(3), // Global Progress
                Constraint::Min(10),   // 2x2 Grid
                Constraint::Length(3), // Footer
            ])
            .split(area);

        self.render_header(frame, main_layout[0], theme);
        self.render_global_progress(frame, main_layout[1], self.global_progress, theme);

        // 2x2 Grid
        let grid_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(main_layout[2]);

        let top_row = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(grid_layout[0]);

        let bottom_row = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(grid_layout[1]);

        self.render_qwerty_card(
            frame,
            top_row[0],
            &self.qwerty_progress,
            self.selected_card == DashboardCard::QwertyTraining,
            theme,
        );
        self.render_vim_card(
            frame,
            top_row[1],
            &self.vim_progress,
            self.selected_card == DashboardCard::VimIntroduction,
            theme,
        );
        self.render_combined_card(
            frame,
            bottom_row[0],
            self.selected_card == DashboardCard::CombinedTraining,
            theme,
        );
        self.render_sandbox_card(
            frame,
            bottom_row[1],
            self.selected_card == DashboardCard::FreePractice,
            theme,
        );

        self.render_footer(frame, main_layout[3], theme);
    }

    fn render_header(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let block = Block::default()
            .borders(Borders::ALL)
            .style(Style::default().fg(theme.foreground));

        let paragraph = Paragraph::new("AZERTY→QWERTY + Vim Trainer")
            .block(block)
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.highlight).bold());

        frame.render_widget(paragraph, area);
    }

    fn render_global_progress(&self, frame: &mut Frame, area: Rect, percent: f32, theme: &ThemeColors) {
        let width = area.width.saturating_sub(30) as usize;
        let filled = ((percent / 100.0) * width as f32) as usize;
        let bar = format!(
            "Global Progress: [{}{}] {:.0}%",
            "█".repeat(filled),
            "░".repeat(width.saturating_sub(filled)),
            percent
        );

        let paragraph = Paragraph::new(bar)
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.highlight));

        frame.render_widget(paragraph, area);
    }

    fn render_qwerty_card(
        &self,
        frame: &mut Frame,
        area: Rect,
        progress: &ProgressInfo,
        is_selected: bool,
        theme: &ThemeColors,
    ) {
        let block = Block::default()
            .title("[1] QWERTY Training")
            .borders(Borders::ALL)
            .border_style(if is_selected {
                Style::default().fg(theme.accent)
            } else {
                Style::default().fg(theme.secondary)
            });

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let text = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                "Home Row, Top Row, Bottom Row",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(vec![Span::styled(
                "Symbols & Numbers",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                format!(
                    "Current: Level {}/{}",
                    progress.current_level, progress.total_levels
                ),
                Style::default().fg(theme.highlight),
            )]),
            Line::from(vec![Span::styled(
                if let Some(date) = progress.last_accessed {
                    format!("Last: {}", date.format("%Y-%m-%d"))
                } else {
                    "Never practiced".to_string()
                },
                Style::default().fg(theme.secondary).italic(),
            )]),
            self.render_progress_bar(progress.progress_percent, 20, theme),
            Line::from(""),
            Line::from(vec![Span::styled(
                "[Enter] Continue",
                Style::default().fg(theme.success),
            )]),
        ];

        let paragraph = Paragraph::new(text).alignment(Alignment::Center);
        frame.render_widget(paragraph, inner);
    }

    fn render_vim_card(
        &self,
        frame: &mut Frame,
        area: Rect,
        progress: &ProgressInfo,
        is_selected: bool,
        theme: &ThemeColors,
    ) {
        let block = Block::default()
            .title("[2] Vim Introduction")
            .borders(Borders::ALL)
            .border_style(if is_selected {
                Style::default().fg(theme.accent)
            } else {
                Style::default().fg(theme.secondary)
            });

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let text = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                "hjkl Navigation",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(vec![Span::styled(
                "Word Motions & Text Objects",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                format!(
                    "Current: Lesson {}/{}",
                    progress.current_level, progress.total_levels
                ),
                Style::default().fg(theme.highlight),
            )]),
            Line::from(vec![Span::styled(
                if let Some(date) = progress.last_accessed {
                    format!("Last: {}", date.format("%Y-%m-%d"))
                } else {
                    "Never practiced".to_string()
                },
                Style::default().fg(theme.secondary).italic(),
            )]),
            self.render_progress_bar(progress.progress_percent, 20, theme),
            Line::from(""),
            Line::from(vec![Span::styled(
                "[Enter] Start",
                Style::default().fg(theme.success),
            )]),
        ];

        let paragraph = Paragraph::new(text).alignment(Alignment::Center);
        frame.render_widget(paragraph, inner);
    }

    fn render_combined_card(&self, frame: &mut Frame, area: Rect, is_selected: bool, theme: &ThemeColors) {
        let block = Block::default()
            .title("[3] Combined Training")
            .borders(Borders::ALL)
            .border_style(if is_selected {
                Style::default().fg(theme.accent)
            } else {
                Style::default().fg(theme.secondary)
            });

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let text = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                "Mix QWERTY + Vim",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(vec![Span::styled(
                "Challenges",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Practice typing while using",
                Style::default().fg(theme.secondary),
            )]),
            Line::from(vec![Span::styled(
                "Vim commands efficiently",
                Style::default().fg(theme.secondary),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "[c] Start (Locked)",
                Style::default().fg(theme.error),
            )]),
        ];

        let paragraph = Paragraph::new(text).alignment(Alignment::Center);
        frame.render_widget(paragraph, inner);
    }

    fn render_sandbox_card(&self, frame: &mut Frame, area: Rect, is_selected: bool, theme: &ThemeColors) {
        let block = Block::default()
            .title("[4] Free Practice")
            .borders(Borders::ALL)
            .border_style(if is_selected {
                Style::default().fg(theme.accent)
            } else {
                Style::default().fg(theme.secondary)
            });

        let inner = block.inner(area);
        frame.render_widget(block, area);

        let text = vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                "Open sandbox mode",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(vec![Span::styled(
                "Import your own files",
                Style::default().fg(theme.foreground),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Practice with real code",
                Style::default().fg(theme.secondary),
            )]),
            Line::from(vec![Span::styled(
                "using Vim bindings",
                Style::default().fg(theme.secondary),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "[f] Open Editor",
                Style::default().fg(theme.success),
            )]),
        ];

        let paragraph = Paragraph::new(text).alignment(Alignment::Center);
        frame.render_widget(paragraph, inner);
    }

    fn render_progress_bar(&self, percent: f32, width: usize, theme: &ThemeColors) -> Line<'_> {
        let filled = (percent / 100.0 * width as f32) as usize;
        let bar = format!(
            "[{}{}]",
            "█".repeat(filled),
            "░".repeat(width.saturating_sub(filled))
        );

        Line::from(vec![Span::styled(bar, Style::default().fg(theme.success))])
    }

    fn render_footer(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let text = vec![Line::from(vec![
            Span::styled("[s] Statistics", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[C] Configuration", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[a] About", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[?] Help", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[q] Quit", Style::default().fg(theme.error)),
        ])];

        let paragraph = Paragraph::new(text).alignment(Alignment::Center);

        frame.render_widget(paragraph, area);
    }
}
