use crate::config::{ConfigManager, Theme, ThemeColors};
use crossterm::event::KeyCode;
use ratatui::{
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub enum ConfigAction {
    Continue,
    BackToMenu,
}

pub struct ConfigScreen {
    config_manager: ConfigManager,
    selected_option: usize,
    edit_mode: bool,
    #[allow(dead_code)]
    themes: Vec<Theme>,
}

#[allow(dead_code)]
impl ConfigScreen {
    pub fn new(config_manager: ConfigManager) -> Self {
        let themes = Theme::all_themes();
        Self {
            config_manager,
            selected_option: 0,
            edit_mode: false,
            themes,
        }
    }

    pub fn config_manager(&self) -> &ConfigManager {
        &self.config_manager
    }

    pub fn config_manager_mut(&mut self) -> &mut ConfigManager {
        &mut self.config_manager
    }

    pub fn into_config_manager(self) -> ConfigManager {
        self.config_manager
    }

    fn get_options(&self) -> Vec<ConfigOption> {
        let config = self.config_manager.get_config();
        vec![
            ConfigOption::ThemeSelect {
                current: config.general.theme.clone(),
            },
            ConfigOption::Toggle {
                label: "Show Keyboard".to_string(),
                value: config.general.show_keyboard,
            },
            ConfigOption::Toggle {
                label: "Enable Sound".to_string(),
                value: config.general.sound_enabled,
            },
            ConfigOption::Toggle {
                label: "Show AZERTY Overlay".to_string(),
                value: config.qwerty.show_azerty_overlay,
            },
            ConfigOption::NumberInput {
                label: "Target WPM".to_string(),
                value: config.qwerty.target_wpm,
                min: 10,
                max: 200,
            },
            ConfigOption::NumberInput {
                label: "Min Accuracy (%)".to_string(),
                value: config.qwerty.min_accuracy as u32,
                min: 50,
                max: 100,
            },
            ConfigOption::Toggle {
                label: "Show Vim Cheatsheet".to_string(),
                value: config.vim.show_cheatsheet,
            },
            ConfigOption::Toggle {
                label: "Vim Strict Mode".to_string(),
                value: config.vim.strict_mode,
            },
            ConfigOption::LanguageSelect {
                current: config.general.language.clone(),
            },
            ConfigOption::ResetDefaults,
        ]
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, theme_colors: &ThemeColors) {
        let options = self.get_options();

        let block = Block::default()
            .title("Configuration")
            .borders(Borders::ALL);

        let inner = block.inner(area);
        frame.render_widget(block, area);

        if inner.height < 3 {
            return;
        }

        let header = Paragraph::new("Use Up/Down to navigate, Enter to edit, Esc to go back");
        frame.render_widget(header, Rect::new(inner.x, inner.y, inner.width, 1));

        let mut content_lines = Vec::new();

        for (i, opt) in options.iter().enumerate() {
            let is_selected = i == self.selected_option;
            let prefix = if is_selected {
                if self.edit_mode {
                    "→ "
                } else {
                    "> "
                }
            } else {
                "  "
            };

            let line = match opt {
                ConfigOption::ThemeSelect { current } => {
                    format!("{}Theme: {}", prefix, current)
                }
                ConfigOption::Toggle { label, value } => {
                    format!("{}{}: {}", prefix, label, if *value { "Yes" } else { "No" })
                }
                ConfigOption::NumberInput { label, value, .. } => {
                    format!("{}{}: {}", prefix, label, value)
                }
                ConfigOption::LanguageSelect { current } => {
                    format!("{}Language: {}", prefix, current)
                }
                ConfigOption::ResetDefaults => {
                    format!("{}Reset to Defaults", prefix)
                }
            };

            let style = if is_selected {
                Style::default()
                    .bg(theme_colors.accent)
                    .fg(theme_colors.background)
            } else {
                Style::default().fg(theme_colors.foreground)
            };

            content_lines.push((line, style));
        }

        let start_y = inner.y + 1;
        let available_height = inner.height.saturating_sub(2);

        for (i, (line, style)) in content_lines.iter().enumerate() {
            if i < available_height as usize {
                let line_widget = Paragraph::new(line.as_str()).style(*style);
                frame.render_widget(
                    line_widget,
                    Rect::new(inner.x, start_y + i as u16, inner.width, 1),
                );
            }
        }

        if self.edit_mode {
            let edit_help = Paragraph::new("Left/Right: change value, Enter: confirm, Esc: cancel");
            frame.render_widget(
                edit_help.style(Style::default().fg(theme_colors.success)),
                Rect::new(inner.x, inner.y + inner.height - 1, inner.width, 1),
            );
        }
    }

    pub fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> ConfigAction {
        use crossterm::event::KeyEventKind;

        // Sous Windows, ignorer les événements Repeat et Release pour éviter les doubles déclenchements
        if key.kind != KeyEventKind::Press {
            return ConfigAction::Continue;
        }

        let options = self.get_options();

        match key.code {
            KeyCode::Esc => {
                return ConfigAction::BackToMenu;
            }
            KeyCode::Up => {
                if !self.edit_mode && self.selected_option > 0 {
                    self.selected_option -= 1;
                }
            }
            KeyCode::Down => {
                if !self.edit_mode && self.selected_option < options.len() - 1 {
                    self.selected_option += 1;
                }
            }
            KeyCode::Enter => {
                self.edit_mode = !self.edit_mode;
            }
            KeyCode::Left | KeyCode::Right if self.edit_mode => {
                self.handle_edit(key.code == KeyCode::Right);
            }
            _ => {}
        }

        ConfigAction::Continue
    }

    fn handle_edit(&mut self, increment: bool) {
        let config = self.config_manager.get_config_mut();

        match self.selected_option {
            0 => {
                let themes = Theme::all_themes();
                let current_theme = &config.general.theme;
                let current_idx = themes
                    .iter()
                    .position(|t: &Theme| t.name().to_lowercase() == current_theme.to_lowercase())
                    .unwrap_or(0);

                let new_idx = if increment {
                    (current_idx + 1) % themes.len()
                } else if current_idx == 0 {
                    themes.len() - 1
                } else {
                    current_idx - 1
                };

                config.general.theme = themes[new_idx].name().to_lowercase();
            }
            1 => {
                config.general.show_keyboard = !config.general.show_keyboard;
            }
            2 => {
                config.general.sound_enabled = !config.general.sound_enabled;
            }
            3 => {
                config.qwerty.show_azerty_overlay = !config.qwerty.show_azerty_overlay;
            }
            4 => {
                let step = 5;
                config.qwerty.target_wpm =
                    config.qwerty.target_wpm.saturating_add(step).clamp(10, 200);
            }
            5 => {
                let step = 5;
                config.qwerty.min_accuracy =
                    (config.qwerty.min_accuracy as i32 + step).clamp(50, 100) as f32;
            }
            6 => {
                config.vim.show_cheatsheet = !config.vim.show_cheatsheet;
            }
            7 => {
                config.vim.strict_mode = !config.vim.strict_mode;
            }
            8 => {
                if config.general.language == "fr" {
                    config.general.language = "en".to_string();
                } else {
                    config.general.language = "fr".to_string();
                }
            }
            9 => {
                config.general.theme = "dracula".to_string();
                config.general.language = "fr".to_string();
                config.general.show_keyboard = true;
                config.general.sound_enabled = true;
                config.qwerty.target_wpm = 60;
                config.qwerty.min_accuracy = 95.0;
                config.qwerty.show_azerty_overlay = true;
                config.vim.show_cheatsheet = true;
                config.vim.strict_mode = false;
                self.edit_mode = false;
            }
            _ => {}
        }

        let _ = self.config_manager.save();
    }
}

enum ConfigOption {
    ThemeSelect {
        current: String,
    },
    Toggle {
        label: String,
        value: bool,
    },
    NumberInput {
        label: String,
        value: u32,
        #[allow(dead_code)]
        min: u32,
        #[allow(dead_code)]
        max: u32,
    },
    LanguageSelect {
        current: String,
    },
    ResetDefaults,
}
