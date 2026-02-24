use crossterm::event::{self, Event};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io;

use crate::audio_manager::{AudioManager, SoundType};
use crate::config::{ConfigManager, ThemeColors};
use crate::models::{LessonCategory, LessonManager, Session};
use crate::modes::{
    CombinedAction, CombinedMode, ConfigAction, ConfigScreen, Dashboard, DashboardCard, HelpType,
    HelpView, LessonSelection, QwertyMode, SandboxAction, SandboxMode, StatsView, VimAction,
    VimLessonMode,
};
use crate::stats_manager::StatsManager;
use crate::ui::confirmation::{ConfirmationDialog, DialogManager};
use crate::ui::themes::get_theme_colors;
use crate::ui::widgets::{KeyboardWidget, TypingArea, VimContentWidget};

pub struct App {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    should_quit: bool,
    lesson_manager: LessonManager,
    stats_manager: StatsManager,
    config_manager: ConfigManager,
    audio_manager: AudioManager,
    current_mode: AppMode,
    last_cheat_detected: Option<std::time::Instant>,
    dialog_manager: DialogManager,
}

pub enum AppMode {
    Dashboard(Dashboard),
    LessonSelection(LessonSelection),
    Qwerty(QwertyMode),
    Vim(VimLessonMode),
    Combined(CombinedMode),
    Stats(StatsView),
    Sandbox(SandboxMode),
    Config(ConfigScreen),
    Help(HelpView),
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;

        let mut lesson_manager = LessonManager::new();
        lesson_manager.load_from_directory("data/lessons")?;

        let stats_manager = StatsManager::new()?;

        let config_manager = ConfigManager::new()?;

        let mut audio_manager = AudioManager::new();
        audio_manager.set_enabled(config_manager.get_config().general.sound_enabled);

        let dashboard = Dashboard::new(&stats_manager, &lesson_manager);

        Ok(Self {
            terminal,
            should_quit: false,
            lesson_manager,
            stats_manager,
            config_manager,
            audio_manager,
            current_mode: AppMode::Dashboard(dashboard),
            last_cheat_detected: None,
            dialog_manager: DialogManager::new(),
        })
    }

    fn get_theme(&self) -> ThemeColors {
        get_theme_colors(&self.config_manager.get_config().general.theme)
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        while !self.should_quit {
            let theme = self.get_theme();
            self.terminal.draw(|f| match &self.current_mode {
                AppMode::Dashboard(dashboard) => {
                    dashboard.render(f, f.size(), &theme);
                }
                AppMode::LessonSelection(selection) => {
                    Self::render_lesson_selection(f, selection, &theme, &self.stats_manager);
                }
                AppMode::Qwerty(qwerty_mode) => {
                    Self::render_qwerty_mode(f, qwerty_mode, &theme);
                }
                AppMode::Vim(vim_mode) => {
                    Self::render_vim_mode(f, vim_mode, &theme, self.last_cheat_detected);
                }
                AppMode::Combined(combined_mode) => {
                    Self::render_combined_mode(f, combined_mode, &theme, self.last_cheat_detected);
                }
                AppMode::Stats(stats_view) => {
                    Self::render_stats_view(f, stats_view, &theme);
                }
                AppMode::Sandbox(sandbox_mode) => {
                    Self::render_sandbox_mode(f, sandbox_mode, &theme, self.last_cheat_detected);
                }
                AppMode::Config(config_screen) => {
                    config_screen.render(f, f.size(), &theme);
                }
                AppMode::Help(help_view) => {
                    help_view.render(f, f.size(), &theme);
                }
            })?;

            if self.dialog_manager.has_active_dialog() {
                self.terminal.draw(|f| {
                    if let Some(dialog) = self.dialog_manager.current_dialog() {
                        Self::render_confirmation_dialog(f, dialog, &theme);
                    }
                })?;
            }

            match event::read()? {
                Event::Key(key) => {
                    self.handle_key_event(key)?;
                }
                Event::Mouse(mouse) => {
                    // Block mouse clicks/drags in Vim modes if strict_mode is enabled
                    let strict_mode = self.config_manager.get_config().vim.strict_mode;
                    if strict_mode {
                        let is_vim_mode = matches!(
                            self.current_mode,
                            AppMode::Vim(_) | AppMode::Combined(_) | AppMode::Sandbox(_)
                        );
                        if is_vim_mode && matches!(mouse.kind, crossterm::event::MouseEventKind::Down(_) | crossterm::event::MouseEventKind::Drag(_)) {
                            self.audio_manager.play(SoundType::Error);
                            self.last_cheat_detected = Some(std::time::Instant::now());
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn render_lesson_selection(
        frame: &mut ratatui::Frame,
        selection: &LessonSelection,
        theme: &ThemeColors,
        stats_manager: &StatsManager,
    ) {
        use ratatui::layout::{Constraint, Direction, Layout};
        use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};

        let main_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(40), // Lesson List
                Constraint::Percentage(60), // Lesson Details
            ])
            .split(frame.size());

        // 1. Lesson List
        let list_block = Block::default()
            .title(" Select a Lesson ")
            .borders(Borders::ALL)
            .style(Style::default().fg(theme.foreground));

        let items: Vec<ListItem> = selection
            .lessons()
            .iter()
            .enumerate()
            .map(|(i, lesson)| {
                let is_selected = i == selection.selected();
                let summary = stats_manager.get_lesson_summary(&lesson.id);
                
                let style = if is_selected {
                    Style::default().bg(theme.accent).fg(theme.background)
                } else {
                    Style::default().fg(theme.foreground)
                };

                let status_icon = if summary.completion_count > 0 { "✓ " } else { "  " };

                ListItem::new(format!(
                    "{} {:02}. {}",
                    status_icon, lesson.level, lesson.title
                ))
                .style(style)
            })
            .collect();

        let list = List::new(items).block(list_block);
        frame.render_widget(list, main_layout[0]);

        // 2. Lesson Details
        if let Some(lesson) = selection.selected_lesson() {
            let details_block = Block::default()
                .title(format!(" Details: {} ", lesson.title))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.accent));
            
            let inner_area = details_block.inner(main_layout[1]);
            frame.render_widget(details_block, main_layout[1]);

            let details_layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1), // Level/Category
                    Constraint::Length(1), // Spacer
                    Constraint::Min(3),    // Description
                    Constraint::Length(1), // Spacer
                    Constraint::Length(5), // Stats/Info
                    Constraint::Length(1), // Spacer
                    Constraint::Length(4), // User Stats
                    Constraint::Min(1),    // Focus Keys
                ])
                .split(inner_area);

            // Level & Category
            let category_name = format!("{:?}", lesson.category);
            let meta_text = vec![Line::from(vec![
                Span::styled("Track: ", Style::default().fg(theme.secondary)),
                Span::styled(category_name, Style::default().fg(theme.highlight).bold()),
                Span::raw(" | "),
                Span::styled("Level: ", Style::default().fg(theme.secondary)),
                Span::styled(format!("{}", lesson.level), Style::default().fg(theme.highlight).bold()),
            ])];
            frame.render_widget(Paragraph::new(meta_text), details_layout[0]);

            // Description
            let description = Paragraph::new(lesson.description.as_str())
                .wrap(Wrap { trim: true })
                .style(Style::default().fg(theme.foreground));
            frame.render_widget(description, details_layout[2]);

            // Stats & Info
            let stats_text = vec![
                Line::from(vec![
                    Span::styled("• Duration: ", Style::default().fg(theme.secondary)),
                    Span::styled(format!("~{} min", lesson.estimated_duration_minutes), Style::default().fg(theme.foreground)),
                ]),
                Line::from(vec![
                    Span::styled("• Exercises: ", Style::default().fg(theme.secondary)),
                    Span::styled(format!("{}", lesson.exercises.len()), Style::default().fg(theme.foreground)),
                ]),
                Line::from(vec![
                    Span::styled("• Target WPM: ", Style::default().fg(theme.secondary)),
                    Span::styled(format!("{}", lesson.target_wpm), Style::default().fg(theme.success)),
                ]),
                Line::from(vec![
                    Span::styled("• Target Acc: ", Style::default().fg(theme.secondary)),
                    Span::styled(format!("{}%", lesson.target_accuracy), Style::default().fg(theme.success)),
                ]),
            ];
            frame.render_widget(Paragraph::new(stats_text), details_layout[4]);

            // User Stats
            let summary = stats_manager.get_lesson_summary(&lesson.id);
            let user_stats_text = if summary.completion_count > 0 {
                vec![
                    Line::from(Span::styled("Your Performance:", Style::default().fg(theme.warning).bold())),
                    Line::from(vec![
                        Span::styled(" • Completions: ", Style::default().fg(theme.secondary)),
                        Span::styled(format!("{}", summary.completion_count), Style::default().fg(theme.foreground)),
                    ]),
                    Line::from(vec![
                        Span::styled(" • Best WPM:    ", Style::default().fg(theme.secondary)),
                        Span::styled(format!("{:.1}", summary.best_wpm), Style::default().fg(theme.highlight)),
                    ]),
                    Line::from(vec![
                        Span::styled(" • Best Acc:    ", Style::default().fg(theme.secondary)),
                        Span::styled(format!("{:.1}%", summary.best_accuracy), Style::default().fg(theme.highlight)),
                    ]),
                ]
            } else {
                vec![Line::from(Span::styled("Not completed yet", Style::default().fg(theme.secondary).italic()))]
            };
            frame.render_widget(Paragraph::new(user_stats_text), details_layout[6]);

            // Focus Keys
            if !lesson.focus_keys.is_empty() {
                let keys: String = lesson.focus_keys.iter().map(|c| format!("[{}]", c)).collect::<Vec<_>>().join(" ");
                let focus_text = vec![
                    Line::from(""),
                    Line::from(Span::styled("Focus Keys:", Style::default().fg(theme.warning).bold())),
                    Line::from(Span::styled(keys, Style::default().fg(theme.highlight))),
                ];
                frame.render_widget(Paragraph::new(focus_text), details_layout[7]);
            }
        }
    }

    fn render_stats_view(frame: &mut ratatui::Frame, stats_view: &StatsView, theme: &ThemeColors) {
        stats_view.render(frame, frame.size(), theme);
    }

    fn render_qwerty_mode(
        frame: &mut ratatui::Frame,
        qwerty_mode: &QwertyMode,
        theme: &ThemeColors,
    ) {
        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Header
                Constraint::Min(3),     // Target Text
                Constraint::Min(3),     // Your Input
                Constraint::Length(1),  // Progress Bar
                Constraint::Length(10), // Keyboard
                Constraint::Length(3),  // Stats Footer
                Constraint::Length(3),  // Help Footer
            ])
            .split(frame.size());

        // Header
        let (current, total) = qwerty_mode.get_progress();
        let header_text = format!(
            "{} | Exercise {}/{}",
            qwerty_mode.get_lesson_title(),
            current,
            total
        );

        let header = Paragraph::new(header_text).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(header, main_layout[0]);

        let exercise = qwerty_mode.current_exercise();
        let user_input = qwerty_mode.get_user_input();

        // Target Text Block
        let target_block = Block::default()
            .title(" Target Text ")
            .borders(Borders::ALL)
            .style(Style::default().fg(theme.secondary));
        let target_area = target_block.inner(main_layout[1]);
        frame.render_widget(target_block, main_layout[1]);

        // Rendering target text with current character highlight
        let mut target_spans = Vec::new();
        for (i, c) in exercise.content.chars().enumerate() {
            if i == user_input.len() {
                target_spans.push(Span::styled(
                    c.to_string(),
                    Style::default().bg(theme.warning).fg(theme.background).add_modifier(Modifier::BOLD),
                ));
            } else if i < user_input.len() {
                target_spans.push(Span::styled(c.to_string(), Style::default().fg(theme.foreground)));
            } else {
                target_spans.push(Span::styled(c.to_string(), Style::default().fg(theme.secondary)));
            }
        }
        let target_paragraph = Paragraph::new(Line::from(target_spans)).wrap(ratatui::widgets::Wrap { trim: false });
        frame.render_widget(target_paragraph, target_area);

        // Your Input Block
        let input_block = Block::default()
            .title(" Your Input ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent));
        let input_area = input_block.inner(main_layout[2]);
        frame.render_widget(input_block, main_layout[2]);

        let typing_area = TypingArea::new(&exercise.content, user_input, theme);
        frame.render_widget(typing_area, input_area);

        // Progress Bar
        let progress = (user_input.len() as f32 / exercise.content.len() as f32).min(1.0);
        let width = main_layout[3].width.saturating_sub(10);
        let filled = (progress * width as f32) as usize;
        let bar_text = format!(
            "Progress: [{}{}] {:.0}%",
            "█".repeat(filled),
            "░".repeat(width as usize - filled),
            progress * 100.0
        );
        let progress_paragraph = Paragraph::new(bar_text)
            .alignment(ratatui::layout::Alignment::Center)
            .style(Style::default().fg(theme.success));
        frame.render_widget(progress_paragraph, main_layout[3]);

        // Clavier
        let next_key = qwerty_mode.get_next_key();
        let error_chars = qwerty_mode.get_error_chars();

        let keyboard = KeyboardWidget::new()
            .highlight(next_key.unwrap_or(' '))
            .with_errors(error_chars)
            .theme_colors(theme);

        // Clavier sans bordure ratatui (le widget a ses propres bordures ASCII)
        frame.render_widget(keyboard, main_layout[4]);

        // Stats Footer
        let wpm = qwerty_mode.calculate_wpm();
        let accuracy = qwerty_mode.calculate_accuracy();
        let stats_text = vec![Line::from(vec![
            Span::styled("WPM: ", Style::default().fg(theme.secondary)),
            Span::styled(format!("{:.1}", wpm), Style::default().fg(theme.highlight).bold()),
            Span::raw(" | "),
            Span::styled("Accuracy: ", Style::default().fg(theme.secondary)),
            Span::styled(format!("{:.1}%", accuracy), Style::default().fg(theme.highlight).bold()),
            Span::raw(" | "),
            Span::styled("Streak: ", Style::default().fg(theme.secondary)),
            Span::styled(format!("{}", 0), Style::default().fg(theme.warning).bold()), // Streak not in QwertyMode yet
        ])];
        let stats_para = Paragraph::new(stats_text)
            .alignment(ratatui::layout::Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title(" Statistics "));
        frame.render_widget(stats_para, main_layout[5]);

        // Help Footer
        let footer_text = if qwerty_mode.is_complete() {
            "Exercise complete! [Enter]: Next | [R]: Retry | [Esc]: Menu"
        } else {
            "Type the text above | [Esc]: Menu | [Backspace]: Delete | [Tab]: Toggle AZERTY"
        };

        let footer = Paragraph::new(footer_text).alignment(ratatui::layout::Alignment::Center).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(footer, main_layout[6]);
    }

    fn render_vim_mode(
        frame: &mut ratatui::Frame,
        vim_mode: &VimLessonMode,
        theme: &ThemeColors,
        last_cheat_detected: Option<std::time::Instant>,
    ) {
        use ratatui::layout::{Alignment, Constraint, Direction, Layout};
        use ratatui::widgets::{Block, Borders, Paragraph};

        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Length(6), // Goal & Instructions
                Constraint::Min(10),   // Editor
                Constraint::Length(7), // Structured Cheat Sheet
                Constraint::Length(3), // Footer
            ])
            .split(frame.size());

        // 1. Header
        let progress = format!(
            "{}/{}",
            vim_mode.current_exercise_idx() + 1,
            vim_mode.total_exercises()
        );
        let mode_indicator = match vim_mode.vim_state().mode {
            crate::models::vim_state::VimMode::Normal => "NORMAL",
            crate::models::vim_state::VimMode::Insert => "INSERT",
            crate::models::vim_state::VimMode::Visual => "VISUAL",
            crate::models::vim_state::VimMode::Command => "COMMAND",
            crate::models::vim_state::VimMode::Search => "SEARCH",
        };

        let header_text = format!(
            "{} | Exercise: {} | Mode: {}",
            vim_mode.lesson().title,
            progress,
            mode_indicator
        );

        let header = Paragraph::new(header_text).alignment(Alignment::Center).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(header, main_layout[0]);

        // 2. Goal & Instructions
        let exercise = vim_mode.current_exercise();
        let task_text = exercise.task.as_deref().unwrap_or("Achieve the target state");
        let hint_text = exercise.hint.as_deref().unwrap_or("No hint available");

        let goal_text = vec![
            Line::from(vec![
                Span::styled("Goal: ", Style::default().fg(theme.accent).bold()),
                Span::styled(task_text, Style::default().fg(theme.highlight)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Hint: ", Style::default().fg(theme.secondary).italic()),
                Span::styled(hint_text, Style::default().fg(theme.foreground).italic()),
            ]),
        ];

        let goal_block = Block::default()
            .title(" Objectives ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent));
        let goal_paragraph = Paragraph::new(goal_text)
            .block(goal_block)
            .alignment(Alignment::Left);
        frame.render_widget(goal_paragraph, main_layout[1]);

        // 3. Editor area
        let content_block = Block::default()
            .title(" Vim Editor ")
            .borders(Borders::ALL)
            .style(Style::default().fg(theme.foreground));
        let content_area = content_block.inner(main_layout[2]);
        frame.render_widget(content_block, main_layout[2]);

        let vim_content = VimContentWidget::new(
            vim_mode.content(),
            vim_mode.vim_state().cursor_position,
            vim_mode.vim_state().mode,
            theme,
        );
        frame.render_widget(vim_content, content_area);

        // 4. Structured Cheat Sheet
        let cheat_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(33),
                Constraint::Percentage(33),
                Constraint::Percentage(34),
            ])
            .split(main_layout[3]);

        // Categories
        let nav_text = vec![
            Line::from("h j k l : Left Down Up Right"),
            Line::from("w b e   : Word Motions"),
            Line::from("0 $ ^   : Line Start/End"),
            Line::from("gg G    : File Start/End"),
        ];
        let edit_text = vec![
            Line::from("i a o   : Insert/Append/Open"),
            Line::from("x dd dw : Delete Char/Line/Word"),
            Line::from("r cw cc : Replace/Change"),
            Line::from("u Ctrl+R: Undo/Redo"),
        ];
        let obj_text = vec![
            Line::from("iw aw   : In/Around Word"),
            Line::from("i\" a\"   : In/Around Quotes"),
            Line::from("i( a(   : In/Around Parens"),
            Line::from("it at   : In/Around Tags"),
        ];

        frame.render_widget(
            Paragraph::new(nav_text).block(Block::default().title(" Navigation ").borders(Borders::ALL).border_style(Style::default().fg(theme.secondary))),
            cheat_layout[0]
        );
        frame.render_widget(
            Paragraph::new(edit_text).block(Block::default().title(" Editing ").borders(Borders::ALL).border_style(Style::default().fg(theme.secondary))),
            cheat_layout[1]
        );
        frame.render_widget(
            Paragraph::new(obj_text).block(Block::default().title(" Objects ").borders(Borders::ALL).border_style(Style::default().fg(theme.secondary))),
            cheat_layout[2]
        );

        // 5. Footer with Command Buffer
        let command_buffer = &vim_mode.vim_state().command_buffer;
        let search_buffer = &vim_mode.vim_state().search_state.pattern;
        
        let mut footer_text = if vim_mode.is_completed() {
            Line::from("Exercise complete! [Enter]: Next | [Esc]: Menu")
        } else {
            match vim_mode.vim_state().mode {
                crate::models::vim_state::VimMode::Normal => {
                    let cmd = if command_buffer.is_empty() {
                        "Waiting for command..."
                    } else {
                        command_buffer
                    };
                    Line::from(format!("NORMAL | Command: {} | [Esc]: Menu", cmd))
                }
                crate::models::vim_state::VimMode::Insert => {
                    Line::from("INSERT | Type to insert | [Esc]: Normal")
                }
                crate::models::vim_state::VimMode::Visual => {
                    Line::from("VISUAL | Select text | [Esc]: Normal")
                }
                crate::models::vim_state::VimMode::Command => {
                    Line::from(format!("COMMAND | :{} | [Enter]: Execute | [Esc]: Cancel", command_buffer))
                }
                crate::models::vim_state::VimMode::Search => {
                    Line::from(format!("SEARCH | /{} | [Enter]: Search | [Esc]: Cancel", search_buffer))
                }
            }
        };

        if let Some(last_cheat) = last_cheat_detected {
            if last_cheat.elapsed().as_secs() < 2 {
                footer_text = Line::from(vec![
                    Span::styled("STRICT MODE: ", Style::default().fg(theme.error).bold()),
                    Span::styled("Use hjkl to navigate!", Style::default().fg(theme.error)),
                ]);
            }
        }

        let footer = Paragraph::new(footer_text).alignment(Alignment::Center).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(footer, main_layout[4]);
    }

    fn render_combined_mode(
        frame: &mut ratatui::Frame,
        combined_mode: &CombinedMode,
        theme: &ThemeColors,
        last_cheat_detected: Option<std::time::Instant>,
    ) {
        use ratatui::layout::{Alignment, Constraint, Direction, Layout};
        use ratatui::widgets::{Block, Borders, Paragraph};

        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Length(4), // Instructions
                Constraint::Min(10),   // Split Editors
                Constraint::Length(3), // Stats Bar
                Constraint::Length(3), // Footer
            ])
            .split(frame.size());

        // 1. Header
        let progress = format!(
            "{}/{}",
            combined_mode.current_exercise_idx + 1,
            combined_mode.lesson.exercises.len()
        );
        let mode_indicator = match combined_mode.vim_state.mode {
            crate::models::vim_state::VimMode::Normal => "NORMAL",
            crate::models::vim_state::VimMode::Insert => "INSERT",
            crate::models::vim_state::VimMode::Visual => "VISUAL",
            crate::models::vim_state::VimMode::Command => "COMMAND",
            crate::models::vim_state::VimMode::Search => "SEARCH",
        };

        let header_text = format!(
            "{} | Exercise: {} | Mode: {}",
            combined_mode.lesson.title, progress, mode_indicator
        );

        let header = Paragraph::new(header_text).alignment(Alignment::Center).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(header, main_layout[0]);

        // 2. Instructions
        let exercise = &combined_mode.lesson.exercises[combined_mode.current_exercise_idx];
        let task_text = exercise.task.as_deref().unwrap_or("Refactor the code to match the goal");
        
        let instructions = Paragraph::new(task_text)
            .block(Block::default().title(" Challenge ").borders(Borders::ALL).border_style(Style::default().fg(theme.accent)))
            .alignment(Alignment::Left);
        frame.render_widget(instructions, main_layout[1]);

        // 3. Split Editors
        let editors_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(50),
                Constraint::Percentage(50),
            ])
            .split(main_layout[2]);

        // Before (Your Editor)
        let before_block = Block::default()
            .title(" Current (Edit here) ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.highlight));
        let before_area = before_block.inner(editors_layout[0]);
        frame.render_widget(before_block, editors_layout[0]);

        let vim_content = VimContentWidget::new(
            &combined_mode.content,
            combined_mode.vim_state.cursor_position,
            combined_mode.vim_state.mode,
            theme,
        );
        frame.render_widget(vim_content, before_area);

        // After (Goal)
        let after_block = Block::default()
            .title(" Goal ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.success));
        let after_area = after_block.inner(editors_layout[1]);
        frame.render_widget(after_block, editors_layout[1]);

        let goal_content = VimContentWidget::new(
            &combined_mode.target_content,
            (0, 0), // No cursor for goal
            crate::models::vim_state::VimMode::Normal,
            theme,
        );
        frame.render_widget(goal_content, after_area);

        // 4. Stats Bar
        let efficiency = combined_mode.efficiency_score();
        let elapsed = combined_mode.start_time.map(|t| t.elapsed().as_secs()).unwrap_or(0);
        let time_text = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);

        let stats_text = vec![Line::from(vec![
            Span::styled("Time: ", Style::default().fg(theme.secondary)),
            Span::styled(time_text, Style::default().fg(theme.highlight).bold()),
            Span::raw(" | "),
            Span::styled("Keystrokes: ", Style::default().fg(theme.secondary)),
            Span::styled(format!("{}", combined_mode.current_keystrokes), Style::default().fg(theme.highlight).bold()),
            Span::raw(" | "),
            Span::styled("Optimal: ", Style::default().fg(theme.secondary)),
            Span::styled(format!("{}", combined_mode.optimal_keystrokes), Style::default().fg(theme.success).bold()),
            Span::raw(" | "),
            Span::styled("Efficiency: ", Style::default().fg(theme.secondary)),
            Span::styled(format!("{}%", efficiency), Style::default().fg(theme.warning).bold()),
        ])];
        
        let stats_para = Paragraph::new(stats_text)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title(" Efficiency "));
        frame.render_widget(stats_para, main_layout[3]);

        // 5. Footer
        let mut footer_content = if combined_mode.completed {
            Line::from("Challenge complete! [Enter]: Next | [Esc]: Menu")
        } else {
            Line::from("Use Vim commands to refactor | [Esc]: Menu")
        };

        if let Some(last_cheat) = last_cheat_detected {
            if last_cheat.elapsed().as_secs() < 2 {
                footer_content = Line::from(vec![
                    Span::styled("STRICT MODE: ", Style::default().fg(theme.error).bold()),
                    Span::styled("Use hjkl to navigate!", Style::default().fg(theme.error)),
                ]);
            }
        }

        let footer = Paragraph::new(footer_content).alignment(Alignment::Center).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(footer, main_layout[4]);
    }

    fn render_sandbox_mode(
        frame: &mut ratatui::Frame,
        sandbox_mode: &SandboxMode,
        theme: &ThemeColors,
        last_cheat_detected: Option<std::time::Instant>,
    ) {
        use ratatui::layout::{Constraint, Direction, Layout};
        use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};

        let main_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header with file info
                Constraint::Min(10),   // Editor content
                Constraint::Length(5), // Stats bar
                Constraint::Length(3), // Footer
            ])
            .split(frame.size());

        // Header with file info
        let filename = sandbox_mode
            .filename()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled".to_string());
        let modified_indicator = if sandbox_mode.is_modified() {
            " [+]"
        } else {
            ""
        };
        let header_text = format!("{}{}", filename, modified_indicator);

        let header = Paragraph::new(header_text).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(header, main_layout[0]);

        // Check if file dialog is shown
        if sandbox_mode.show_file_dialog() {
            // Render file dialog overlay
            let dialog_area = Self::centered_rect(60, 60, frame.size());
            frame.render_widget(Clear, dialog_area);

            let dialog_block = Block::default()
                .title(format!(
                    "Open File - {}",
                    sandbox_mode.file_dialog().unwrap().current_dir().display()
                ))
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground));

            if let Some(dialog) = sandbox_mode.file_dialog() {
                let items: Vec<ListItem> = dialog
                    .get_files()
                    .iter()
                    .enumerate()
                    .map(|(i, path)| {
                        let name = if i == 0 && dialog.current_dir().parent().is_some() {
                            "../".to_string()
                        } else {
                            format!(
                                "{}{}",
                                path.file_name().unwrap_or_default().to_string_lossy(),
                                if path.is_dir() { "/" } else { "" }
                            )
                        };
                        let style = if i == dialog.selected_index() {
                            Style::default().bg(theme.accent).fg(theme.background)
                        } else {
                            Style::default().fg(theme.foreground)
                        };
                        ListItem::new(name).style(style)
                    })
                    .collect();

                let list = List::new(items).block(dialog_block);
                frame.render_widget(list, dialog_area);
            }
        } else {
            // Editor content
            let content_block = Block::default()
                .title(format!(
                    "Vim Sandbox - Mode: {:?}",
                    sandbox_mode.vim_state().mode
                ))
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground));
            let content_area = content_block.inner(main_layout[1]);
            frame.render_widget(content_block, main_layout[1]);

            let vim_content = VimContentWidget::new(
                sandbox_mode.content(),
                sandbox_mode.vim_state().cursor_position,
                sandbox_mode.vim_state().mode,
                theme,
            );
            frame.render_widget(vim_content, content_area);
        }

        // Stats bar
        let wpm = sandbox_mode.wpm_tracker().current_wpm();
        let total_commands = sandbox_mode.vim_stats().total_commands();
        let mode_switches = sandbox_mode.vim_stats().mode_switches;

        let stats_text = format!(
            "WPM: {:.1} | Commands: {} | Mode Switches: {} | :e to open | :w to save | Esc for menu",
            wpm, total_commands, mode_switches
        );
        let stats = Paragraph::new(stats_text).block(
            Block::default()
                .borders(Borders::TOP)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(stats, main_layout[2]);

        // Footer with mode-specific help and messages
        let mut footer_content = if let Some(msg) = sandbox_mode.get_message() {
            Line::from(msg.to_string())
        } else {
            match sandbox_mode.vim_state().mode {
                crate::models::vim_state::VimMode::Normal => {
                    Line::from("hjkl: navigate | i: insert | ::command | /:search | q/@:macro")
                }
                crate::models::vim_state::VimMode::Insert => {
                    Line::from("Type to insert | Esc: normal mode")
                }
                crate::models::vim_state::VimMode::Visual => {
                    Line::from("Visual mode | Esc: normal | d:delete | y:yank")
                }
                crate::models::vim_state::VimMode::Command => {
                    let cmd = &sandbox_mode.vim_state().command_buffer;
                    Line::from(format!(":{} | Enter: execute | Esc: cancel", cmd))
                }
                crate::models::vim_state::VimMode::Search => {
                    let pattern = &sandbox_mode.vim_state().search_state.pattern;
                    Line::from(format!("/{} | Enter: search | Esc: cancel", pattern))
                }
            }
        };

        if let Some(last_cheat) = last_cheat_detected {
            if last_cheat.elapsed().as_secs() < 2 {
                footer_content = Line::from(vec![
                    Span::styled("STRICT MODE: ", Style::default().fg(theme.error).bold()),
                    Span::styled("Use hjkl to navigate!", Style::default().fg(theme.error)),
                ]);
            }
        }

        let footer = Paragraph::new(footer_content).block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme.foreground)),
        );
        frame.render_widget(footer, main_layout[3]);
    }

    fn centered_rect(
        percent_x: u16,
        percent_y: u16,
        r: ratatui::layout::Rect,
    ) -> ratatui::layout::Rect {
        use ratatui::layout::{Constraint, Direction, Layout};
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

    fn render_confirmation_dialog(
        frame: &mut ratatui::Frame,
        dialog: &ConfirmationDialog,
        theme: &ThemeColors,
    ) {
        use ratatui::layout::{Alignment, Constraint, Direction, Layout};
        use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

        let area = Self::centered_rect(50, 20, frame.size());
        frame.render_widget(Clear, area);

        let block = Block::default()
            .title(format!(" {} ", dialog.title))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.accent).bold());

        let inner_area = block.inner(area);
        frame.render_widget(block, area);

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(1),    // Message
                Constraint::Length(1), // Spacer
                Constraint::Length(1), // Options
            ])
            .split(inner_area);

        let message = Paragraph::new(dialog.message.clone())
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });
        frame.render_widget(message, layout[0]);

        let options = Paragraph::new(vec![Line::from(vec![
            Span::styled(" [y] Yes ", Style::default().fg(theme.success).bold()),
            Span::raw("   "),
            Span::styled(" [n] No ", Style::default().fg(theme.error).bold()),
        ])])
        .alignment(Alignment::Center);
        frame.render_widget(options, layout[2]);
    }

    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> anyhow::Result<()> {
        use crossterm::event::{KeyCode, KeyEventKind};

        // Sous Windows, ignorer les événements Repeat et Release pour éviter les doubles déclenchements
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        // Handle dialog events if a dialog is active
        if self.dialog_manager.has_active_dialog() {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                    if let Some(dialog) = self.dialog_manager.current_dialog() {
                        dialog.confirm();
                        // Handle the confirmed action
                        // For now, only 'quit' is handled here
                        self.should_quit = true;
                    }
                    self.dialog_manager.close_current();
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.dialog_manager.close_current();
                }
                _ => {}
            }
            return Ok(());
        }

        match &mut self.current_mode {
            AppMode::Dashboard(dashboard) => match key.code {
                KeyCode::Char('q') => {
                    self.dialog_manager.show(ConfirmationDialog::quit());
                }
                KeyCode::Char('1') => {
                    let lessons = self.lesson_manager.get_qwerty_lessons();
                    self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                }
                KeyCode::Char('2') => {
                    let lessons = self.lesson_manager.get_vim_lessons();
                    self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                }
                KeyCode::Char('3') | KeyCode::Char('c') => {
                    let lessons = self.lesson_manager.get_combined_lessons();
                    self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                }
                KeyCode::Char('4') | KeyCode::Char('f') => {
                    let strict_mode = self.config_manager.get_config().vim.strict_mode;
                    if let Ok(sandbox) = SandboxMode::with_strict_mode(strict_mode) {
                        self.current_mode = AppMode::Sandbox(sandbox);
                    }
                }
                KeyCode::Char('s') => {
                    self.current_mode = AppMode::Stats(StatsView::new(&self.stats_manager));
                }
                KeyCode::Char('C') => {
                    self.current_mode =
                        AppMode::Config(ConfigScreen::new(self.config_manager.clone()));
                }
                KeyCode::Char('a') => {
                    self.current_mode = AppMode::Help(HelpView::new(HelpType::About));
                }
                KeyCode::Char('?') => {
                    self.current_mode = AppMode::Help(HelpView::new(HelpType::GeneralHelp));
                }
                KeyCode::Up | KeyCode::Char('k') => dashboard.move_up(),
                KeyCode::Down | KeyCode::Char('j') => dashboard.move_down(),
                KeyCode::Left | KeyCode::Char('h') => dashboard.move_left(),
                KeyCode::Right | KeyCode::Char('l') => dashboard.move_right(),
                KeyCode::Enter => match dashboard.selected_card {
                    DashboardCard::QwertyTraining => {
                        let lessons = self.lesson_manager.get_qwerty_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    DashboardCard::VimIntroduction => {
                        let lessons = self.lesson_manager.get_vim_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    DashboardCard::CombinedTraining => {
                        let lessons = self.lesson_manager.get_combined_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    DashboardCard::FreePractice => {
                        if let Ok(sandbox) = SandboxMode::new() {
                            self.current_mode = AppMode::Sandbox(sandbox);
                        }
                    }
                },
                _ => {}
            },
            AppMode::LessonSelection(selection) => {
                match key.code {
                    KeyCode::Down | KeyCode::Char('j') => selection.next(),
                    KeyCode::Up | KeyCode::Char('k') => selection.previous(),
                    KeyCode::Esc => {
                        let dashboard = Dashboard::new(&self.stats_manager, &self.lesson_manager);
                        self.current_mode = AppMode::Dashboard(dashboard);
                    }
                    KeyCode::Enter => {
                        if let Some(lesson) = selection.selected_lesson() {
                            // Switch to appropriate mode based on lesson category
                            let lesson_clone = lesson.clone();
                            match lesson.category {
                                LessonCategory::VimNavigation
                                | LessonCategory::VimEditing
                                | LessonCategory::VimTextObjects
                                | LessonCategory::VimAdvanced => {
                                    let strict_mode = self.config_manager.get_config().vim.strict_mode;
                                    self.current_mode =
                                        AppMode::Vim(VimLessonMode::with_strict_mode(lesson_clone, strict_mode));
                                }
                                LessonCategory::Combined => {
                                    let strict_mode = self.config_manager.get_config().vim.strict_mode;
                                    self.current_mode =
                                        AppMode::Combined(CombinedMode::with_strict_mode(lesson_clone, strict_mode));
                                }
                                _ => {
                                    self.current_mode =
                                        AppMode::Qwerty(QwertyMode::new(lesson_clone));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            AppMode::Qwerty(qwerty_mode) => {
                match key.code {
                    KeyCode::Char(c) if !qwerty_mode.is_complete() => {
                        match qwerty_mode.handle_input(c) {
                            crate::modes::qwerty_mode::InputResult::Correct => {
                                self.audio_manager.play(SoundType::Click);
                            }
                            crate::modes::qwerty_mode::InputResult::Error => {
                                self.audio_manager.play(SoundType::Error);
                            }
                            crate::modes::qwerty_mode::InputResult::Complete => {
                                self.audio_manager.play(SoundType::Success);
                            }
                        }
                    }
                    KeyCode::Backspace => {
                        qwerty_mode.handle_backspace();
                    }
                    KeyCode::Enter if qwerty_mode.is_complete() => {
                        if !qwerty_mode.next_exercise() {
                            // Lesson complete, record session and go back to selection
                            let wpm = qwerty_mode.calculate_wpm();
                            let accuracy = qwerty_mode.calculate_accuracy();
                            let progress = qwerty_mode.get_progress();
                            let lesson_title = qwerty_mode.get_lesson_title().to_string();
                            let user_input_len = qwerty_mode.get_user_input().len();
                            let start_time = qwerty_mode.get_start_time();
                            let errors: Vec<char> = qwerty_mode.get_error_chars();

                            let session = Session {
                                id: uuid::Uuid::new_v4().to_string(),
                                date: chrono::Utc::now(),
                                duration_seconds: start_time
                                    .map(|t| t.elapsed().as_secs() as u32)
                                    .unwrap_or(0),
                                lesson_id: qwerty_mode.get_lesson_id().to_string(),
                                lesson_title,
                                exercises_completed: progress.0 as u32,
                                exercises_total: progress.1 as u32,
                                wpm_avg: wpm,
                                wpm_max: wpm,
                                accuracy_avg: accuracy,
                                total_characters: user_input_len,
                                errors: errors
                                    .iter()
                                    .map(|&c| crate::models::KeyError {
                                        position: 0,
                                        expected: ' ',
                                        pressed: c,
                                        timestamp: chrono::Utc::now(),
                                        context: "Exercise".to_string(),
                                    })
                                    .collect(),
                            };
                            self.stats_manager.record_session(session);

                            let lessons = self.lesson_manager.get_qwerty_lessons();
                            self.current_mode =
                                AppMode::LessonSelection(LessonSelection::new(lessons));
                        }
                    }
                    KeyCode::Char('r') if qwerty_mode.is_complete() => {
                        qwerty_mode.reset_current_exercise();
                    }
                    KeyCode::Esc => {
                        let lessons = self.lesson_manager.get_qwerty_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    _ => {}
                }
            }
            AppMode::Vim(vim_mode) => {
                match vim_mode.handle_key_event(key) {
                    VimAction::Continue => {
                        self.audio_manager.play(SoundType::Click);
                    }
                    VimAction::CheatDetected => {
                        self.audio_manager.play(SoundType::Error);
                        self.last_cheat_detected = Some(std::time::Instant::now());
                    }
                    VimAction::ExerciseComplete => {
                        self.audio_manager.play(SoundType::Success);
                    }
                    VimAction::LessonComplete => {
                        // Record session and go back
                        let start_time = vim_mode.start_time();
                        let duration = start_time
                            .map(|t| t.elapsed().as_secs() as u32)
                            .unwrap_or(0);
                        let lesson = vim_mode.lesson();

                        let session = Session {
                            id: uuid::Uuid::new_v4().to_string(),
                            date: chrono::Utc::now(),
                            duration_seconds: duration,
                            lesson_id: lesson.id.clone(),
                            lesson_title: lesson.title.clone(),
                            exercises_completed: lesson.exercises.len() as u32,
                            exercises_total: lesson.exercises.len() as u32,
                            wpm_avg: 0.0, // Vim mode doesn't track WPM yet
                            wpm_max: 0.0,
                            accuracy_avg: 100.0,
                            total_characters: 0,
                            errors: Vec::new(),
                        };
                        self.stats_manager.record_session(session);

                        let lessons = self.lesson_manager.get_vim_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    VimAction::BackToMenu => {
                        let lessons = self.lesson_manager.get_vim_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                }
            }
            AppMode::Combined(combined_mode) => {
                if combined_mode.completed && key.code == KeyCode::Enter {
                    if combined_mode.next_exercise() == CombinedAction::LessonComplete {
                        let lessons = self.lesson_manager.get_combined_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    return Ok(());
                }

                if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) && key.code == KeyCode::Char('r') {
                    combined_mode.reset_current_exercise();
                    return Ok(());
                }

                match combined_mode.handle_key_event(key) {
                    CombinedAction::Continue => {
                        self.audio_manager.play(SoundType::Click);
                    }
                    CombinedAction::CheatDetected => {
                        self.audio_manager.play(SoundType::Error);
                        self.last_cheat_detected = Some(std::time::Instant::now());
                    }
                    CombinedAction::ExerciseComplete => {
                        self.audio_manager.play(SoundType::Success);
                    }
                    CombinedAction::LessonComplete => {
                        // Record session
                        let elapsed = combined_mode.start_time.map(|t| t.elapsed().as_secs() as u32).unwrap_or(0);
                        let efficiency = combined_mode.efficiency_score() as f64;
                        
                        let session = Session {
                            id: uuid::Uuid::new_v4().to_string(),
                            date: chrono::Utc::now(),
                            duration_seconds: elapsed,
                            lesson_id: combined_mode.lesson.id.clone(),
                            lesson_title: combined_mode.lesson.title.clone(),
                            exercises_completed: combined_mode.lesson.exercises.len() as u32,
                            exercises_total: combined_mode.lesson.exercises.len() as u32,
                            wpm_avg: 0.0,
                            wpm_max: 0.0,
                            accuracy_avg: efficiency, // Using efficiency as accuracy for combined
                            total_characters: combined_mode.current_keystrokes as usize,
                            errors: Vec::new(),
                        };
                        self.stats_manager.record_session(session);

                        let lessons = self.lesson_manager.get_combined_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                    CombinedAction::BackToMenu => {
                        let lessons = self.lesson_manager.get_combined_lessons();
                        self.current_mode = AppMode::LessonSelection(LessonSelection::new(lessons));
                    }
                }
            }
            AppMode::Stats(_) => {
                if key.code == KeyCode::Esc {
                    let dashboard = Dashboard::new(&self.stats_manager, &self.lesson_manager);
                    self.current_mode = AppMode::Dashboard(dashboard);
                }
            }
            AppMode::Sandbox(sandbox_mode) => {
                match sandbox_mode.handle_key_event(key) {
                    SandboxAction::Continue => {
                        self.audio_manager.play(SoundType::Click);
                        // Process macro playback if needed
                        if sandbox_mode.should_process_macro() {
                            let action = sandbox_mode.process_macro_playback();
                            if action == SandboxAction::BackToMenu {
                                let dashboard =
                                    Dashboard::new(&self.stats_manager, &self.lesson_manager);
                                self.current_mode = AppMode::Dashboard(dashboard);
                            }
                        }
                    }
                    SandboxAction::CheatDetected => {
                        self.audio_manager.play(SoundType::Error);
                        self.last_cheat_detected = Some(std::time::Instant::now());
                    }
                    SandboxAction::BackToMenu => {
                        let dashboard = Dashboard::new(&self.stats_manager, &self.lesson_manager);
                        self.current_mode = AppMode::Dashboard(dashboard);
                    }
                    SandboxAction::OpenFileDialog => {
                        let _ = sandbox_mode.open_file_dialog();
                    }
                    SandboxAction::SaveFile => {
                        if let Err(e) = sandbox_mode.save_file() {
                            eprintln!("Failed to save file: {}", e);
                        }
                    }
                    SandboxAction::ToggleModified => {
                        // Handled internally
                    }
                }
            }
            AppMode::Config(config_screen) => {
                let action = config_screen.handle_key_event(key);
                // Sync manager on every change to allow real-time preview (e.g. themes)
                self.config_manager = config_screen.config_manager().clone();
                self.audio_manager.set_enabled(self.config_manager.get_config().general.sound_enabled);
                
                if let ConfigAction::BackToMenu = action {
                    let dashboard = Dashboard::new(&self.stats_manager, &self.lesson_manager);
                    self.current_mode = AppMode::Dashboard(dashboard);
                }
            },
            AppMode::Help(help_view) => {
                match key.code {
                    KeyCode::Esc | KeyCode::Char('?') => {
                        let dashboard = Dashboard::new(&self.stats_manager, &self.lesson_manager);
                        self.current_mode = AppMode::Dashboard(dashboard);
                    }
                    KeyCode::Char('a') if matches!(help_view.help_type, HelpType::About) => {
                        let dashboard = Dashboard::new(&self.stats_manager, &self.lesson_manager);
                        self.current_mode = AppMode::Dashboard(dashboard);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
