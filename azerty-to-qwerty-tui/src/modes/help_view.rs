use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Clear},
    Frame,
};

use crate::config::ThemeColors;

pub enum HelpType {
    GeneralHelp,
    About,
}

pub struct HelpView {
    pub help_type: HelpType,
}

impl HelpView {
    pub fn new(help_type: HelpType) -> Self {
        Self { help_type }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        // Create a centered area for the popup
        let popup_area = self.centered_rect(70, 70, area);
        
        // Clear the background of the popup
        frame.render_widget(Clear, popup_area);

        match self.help_type {
            HelpType::GeneralHelp => self.render_help(frame, popup_area, theme),
            HelpType::About => self.render_about(frame, popup_area, theme),
        }
    }

    fn render_help(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let block = Block::default()
            .title(" [?] Help - Keyboard Shortcuts ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent));

        let text = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled(" GLOBAL COMMANDS ", Style::default().fg(theme.highlight).bold()),
            ]),
            Line::from(vec![
                Span::styled(" [q]      ", Style::default().fg(theme.error)),
                Span::raw(" - Quit application"),
            ]),
            Line::from(vec![
                Span::styled(" [Esc]    ", Style::default().fg(theme.secondary)),
                Span::raw(" - Return to previous menu / Dashboard"),
            ]),
            Line::from(vec![
                Span::styled(" [?]      ", Style::default().fg(theme.secondary)),
                Span::raw(" - Show this help screen"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(" DASHBOARD NAVIGATION ", Style::default().fg(theme.highlight).bold()),
            ]),
            Line::from(vec![
                Span::styled(" [1]-[4]  ", Style::default().fg(theme.accent)),
                Span::raw(" - Quick mode selection"),
            ]),
            Line::from(vec![
                Span::styled(" [Arrows] ", Style::default().fg(theme.accent)),
                Span::raw(" - Navigate between cards"),
            ]),
            Line::from(vec![
                Span::styled(" [Enter]  ", Style::default().fg(theme.success)),
                Span::raw(" - Activate selected card"),
            ]),
            Line::from(vec![
                Span::styled(" [s]      ", Style::default().fg(theme.secondary)),
                Span::raw(" - View detailed statistics"),
            ]),
            Line::from(vec![
                Span::styled(" [C]      ", Style::default().fg(theme.secondary)),
                Span::raw(" - Open configuration"),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(" TRAINING MODES ", Style::default().fg(theme.highlight).bold()),
            ]),
            Line::from(vec![
                Span::styled(" [Qwerty] ", Style::default().fg(theme.accent)),
                Span::raw(" - Type the text as shown. Red keys are errors."),
            ]),
            Line::from(vec![
                Span::styled(" [Vim]    ", Style::default().fg(theme.accent)),
                Span::raw(" - Use Vim commands to achieve the target state."),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Press [Esc] or [?] to close", Style::default().fg(theme.secondary).italic()),
            ]),
        ];

        let paragraph = Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Left);
        
        frame.render_widget(paragraph, area);
    }

    fn render_about(&self, frame: &mut Frame, area: Rect, theme: &ThemeColors) {
        let block = Block::default()
            .title(" [a] About Quibord ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent));

        let text = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled(" AZERTY→QWERTY + Vim Trainer ", Style::default().fg(theme.highlight).bold()),
            ]),
            Line::from(vec![
                Span::styled(" Version 0.1.0 ", Style::default().fg(theme.secondary)),
            ]),
            Line::from(""),
            Line::from(" A modern terminal-based application designed to help "),
            Line::from(" French developers transition from AZERTY to QWERTY "),
            Line::from(" layouts while mastering essential Vim commands. "),
            Line::from(""),
            Line::from(vec![
                Span::raw(" Developed with "),
                Span::styled("Rust", Style::default().fg(theme.error)),
                Span::raw(" and "),
                Span::styled("Ratatui", Style::default().fg(theme.success)),
            ]),
            Line::from(""),
            Line::from(" License: MIT "),
            Line::from(" GitHub: github.com/your-repo/quibord "),
            Line::from(""),
            Line::from(""),
            Line::from(vec![
                Span::styled("Press [Esc] or [a] to close", Style::default().fg(theme.secondary).italic()),
            ]),
        ];

        let paragraph = Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Center);
        
        frame.render_widget(paragraph, area);
    }

    fn centered_rect(&self, percent_x: u16, percent_y: u16, r: Rect) -> Rect {
        let popup_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ])
            .split(r);

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ])
            .split(popup_layout[1])[1]
    }
}
