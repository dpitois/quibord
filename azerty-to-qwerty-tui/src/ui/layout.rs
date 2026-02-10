use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render(frame: &mut Frame) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(10),    // Content
            Constraint::Length(3),  // Footer
        ])
        .split(frame.size());
    
    // Header
    let header = Paragraph::new("AZERTY → QWERTY Trainer")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(header, main_layout[0]);
    
    // Content area avec sous-layout
    let content_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(main_layout[1]);
    
    let left = Paragraph::new("Zone gauche")
        .block(Block::default().title("QWERTY").borders(Borders::ALL));
    let right = Paragraph::new("Zone droite")
        .block(Block::default().title("Vim").borders(Borders::ALL));
    
    frame.render_widget(left, content_layout[0]);
    frame.render_widget(right, content_layout[1]);
    
    // Footer
    let footer = Paragraph::new("Press 'q' to quit | Press '?' for help")
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, main_layout[2]);
}
