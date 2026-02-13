//! Application configuration management
//!
//! This module handles loading, saving, and managing application configuration
//! from TOML files stored in the user's config directory.
//!
//! # Configuration Location
//! - Linux: `~/.config/azerty-trainer/config.toml`
//! - macOS: `~/Library/Application Support/azerty-trainer/config.toml`
//! - Windows: `%APPDATA%\azerty-trainer\config.toml`

use anyhow::{Context, Result};
use directories::ProjectDirs;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Application configuration
///
/// Contains all user-configurable settings organized by category.
/// This struct is serialized to/from TOML format.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Config {
    /// General application settings (theme, language, etc.)
    pub general: GeneralConfig,
    /// QWERTY typing mode settings
    pub qwerty: QwertyConfig,
    /// Vim mode settings
    pub vim: VimConfig,
    /// Keyboard shortcut bindings
    pub keybindings: KeyBindings,
}

/// General application configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GeneralConfig {
    /// Color theme name (dracula, gruvbox, nord, solarized, monokai, onedark)
    pub theme: String,
    /// Interface language code (e.g., "fr", "en")
    pub language: String,
    /// Whether to show the on-screen keyboard widget
    pub show_keyboard: bool,
    pub sound_enabled: bool,
}

/// QWERTY typing mode configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct QwertyConfig {
    /// Target typing speed in Words Per Minute
    pub target_wpm: u32,
    /// Minimum required accuracy percentage to pass a lesson
    pub min_accuracy: f32,
    /// Show AZERTY key overlay on the virtual keyboard
    pub show_azerty_overlay: bool,
}

/// Vim mode configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VimConfig {
    /// Display the Vim cheatsheet during exercises
    pub show_cheatsheet: bool,
    /// Strict mode - require exact Vim command sequences
    pub strict_mode: bool,
}

/// Keyboard shortcut configuration
///
/// Defines the keys used for application-wide shortcuts.
/// Note: These are display strings, not the actual key codes.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct KeyBindings {
    /// Key to quit the application
    pub quit: String,
    /// Key to show help
    pub help: String,
    /// Key to return to menu
    pub menu: String,
    /// Key to restart current exercise
    pub restart: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            theme: "dracula".to_string(),
            language: "fr".to_string(),
            show_keyboard: true,
            sound_enabled: false,
        }
    }
}

impl Default for QwertyConfig {
    fn default() -> Self {
        Self {
            target_wpm: 60,
            min_accuracy: 95.0,
            show_azerty_overlay: true,
        }
    }
}

impl Default for VimConfig {
    fn default() -> Self {
        Self {
            show_cheatsheet: true,
            strict_mode: false,
        }
    }
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            quit: "q".to_string(),
            help: "?".to_string(),
            menu: "Esc".to_string(),
            restart: "Ctrl+r".to_string(),
        }
    }
}

pub struct ConfigManager {
    config: Config,
    config_path: PathBuf,
}

impl Clone for ConfigManager {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            config_path: self.config_path.clone(),
        }
    }
}

#[allow(dead_code)]
impl ConfigManager {
    pub fn new() -> Result<Self> {
        let proj_dirs = ProjectDirs::from("com", "azerty-trainer", "azerty-trainer")
            .context("Could not determine project directories")?;

        let config_dir = proj_dirs.config_dir();
        fs::create_dir_all(config_dir)?;

        let config_path = config_dir.join("config.toml");

        let config = if config_path.exists() {
            Self::load_config(&config_path)?
        } else {
            let default = Config::default();
            Self::save_config(&config_path, &default)?;
            default
        };

        Ok(Self {
            config,
            config_path,
        })
    }

    fn load_config(path: &PathBuf) -> Result<Config> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    fn save_config(path: &PathBuf, config: &Config) -> Result<()> {
        let toml = toml::to_string_pretty(config)?;
        fs::write(path, toml)?;
        Ok(())
    }

    pub fn get_config(&self) -> &Config {
        &self.config
    }

    pub fn get_config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    pub fn save(&self) -> Result<()> {
        Self::save_config(&self.config_path, &self.config)
    }

    pub fn set_theme(&mut self, theme: String) {
        self.config.general.theme = theme;
        let _ = self.save();
    }

    pub fn set_target_wpm(&mut self, wpm: u32) {
        self.config.qwerty.target_wpm = wpm;
        let _ = self.save();
    }

    pub fn set_min_accuracy(&mut self, accuracy: f32) {
        self.config.qwerty.min_accuracy = accuracy;
        let _ = self.save();
    }

    pub fn set_show_keyboard(&mut self, show: bool) {
        self.config.general.show_keyboard = show;
        let _ = self.save();
    }

    pub fn set_show_azerty_overlay(&mut self, show: bool) {
        self.config.qwerty.show_azerty_overlay = show;
        let _ = self.save();
    }

    pub fn set_show_cheatsheet(&mut self, show: bool) {
        self.config.vim.show_cheatsheet = show;
        let _ = self.save();
    }

    pub fn set_strict_mode(&mut self, strict: bool) {
        self.config.vim.strict_mode = strict;
        let _ = self.save();
    }

    pub fn set_language(&mut self, language: String) {
        self.config.general.language = language;
        let _ = self.save();
    }

    pub fn reset_to_defaults(&mut self) {
        self.config = Config::default();
        let _ = self.save();
    }
}

/// Color palette for a theme
///
/// Defines all the colors used in the UI for a particular theme.
/// Each theme has its own color values for these semantic roles.
pub struct ThemeColors {
    /// Background color for the application
    pub background: Color,
    /// Primary text color
    pub foreground: Color,
    /// Accent color for highlights and selections
    pub accent: Color,
    /// Color for success states (correct typing)
    pub success: Color,
    /// Color for error states (incorrect typing)
    pub error: Color,
    /// Color for warnings and cautions
    pub warning: Color,
    /// Secondary text color (less important text)
    pub secondary: Color,
    /// Highlight color for special elements
    pub highlight: Color,
}

/// Available color themes for the application
///
/// Each theme provides a complete color palette optimized for
/// readability and reduced eye strain during typing practice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Dracula theme (dark, purple accents)
    #[default]
    Dracula,
    /// Gruvbox theme (dark, retro colors)
    Gruvbox,
    /// Nord theme (dark, arctic colors)
    Nord,
    /// Solarized Dark theme (reduced contrast)
    SolarizedDark,
    /// Monokai theme (dark, vibrant colors)
    Monokai,
    /// One Dark theme (dark, blue accents)
    OneDark,
}

impl Theme {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "dracula" => Theme::Dracula,
            "gruvbox" => Theme::Gruvbox,
            "nord" => Theme::Nord,
            "solarized" | "solarizeddark" => Theme::SolarizedDark,
            "monokai" => Theme::Monokai,
            "onedark" | "one-dark" => Theme::OneDark,
            _ => Theme::Dracula,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Theme::Dracula => "Dracula",
            Theme::Gruvbox => "Gruvbox",
            Theme::Nord => "Nord",
            Theme::SolarizedDark => "Solarized Dark",
            Theme::Monokai => "Monokai",
            Theme::OneDark => "One Dark",
        }
    }

    pub fn colors(&self) -> ThemeColors {
        match self {
            Theme::Dracula => ThemeColors {
                background: Color::Rgb(40, 42, 54),
                foreground: Color::Rgb(248, 248, 242),
                accent: Color::Rgb(139, 233, 253),
                success: Color::Rgb(80, 250, 123),
                error: Color::Rgb(255, 85, 85),
                warning: Color::Rgb(241, 250, 140),
                secondary: Color::Rgb(189, 147, 249),
                highlight: Color::Rgb(255, 121, 198),
            },
            Theme::Gruvbox => ThemeColors {
                background: Color::Rgb(40, 40, 40),
                foreground: Color::Rgb(235, 219, 178),
                accent: Color::Rgb(131, 165, 152),
                success: Color::Rgb(184, 187, 38),
                error: Color::Rgb(204, 36, 29),
                warning: Color::Rgb(215, 153, 33),
                secondary: Color::Rgb(177, 98, 134),
                highlight: Color::Rgb(249, 38, 114),
            },
            Theme::Nord => ThemeColors {
                background: Color::Rgb(46, 52, 64),
                foreground: Color::Rgb(216, 222, 233),
                accent: Color::Rgb(136, 192, 208),
                success: Color::Rgb(163, 190, 140),
                error: Color::Rgb(191, 97, 106),
                warning: Color::Rgb(235, 203, 139),
                secondary: Color::Rgb(129, 161, 193),
                highlight: Color::Rgb(180, 142, 173),
            },
            Theme::SolarizedDark => ThemeColors {
                background: Color::Rgb(0, 43, 54),
                foreground: Color::Rgb(131, 148, 150),
                accent: Color::Rgb(38, 139, 210),
                success: Color::Rgb(133, 153, 0),
                error: Color::Rgb(220, 50, 47),
                warning: Color::Rgb(181, 137, 0),
                secondary: Color::Rgb(108, 113, 196),
                highlight: Color::Rgb(42, 161, 152),
            },
            Theme::Monokai => ThemeColors {
                background: Color::Rgb(39, 40, 34),
                foreground: Color::Rgb(248, 248, 242),
                accent: Color::Rgb(103, 214, 202),
                success: Color::Rgb(166, 226, 46),
                error: Color::Rgb(249, 38, 114),
                warning: Color::Rgb(253, 151, 31),
                secondary: Color::Rgb(189, 147, 249),
                highlight: Color::Rgb(255, 121, 198),
            },
            Theme::OneDark => ThemeColors {
                background: Color::Rgb(40, 44, 52),
                foreground: Color::Rgb(171, 178, 191),
                accent: Color::Rgb(97, 175, 239),
                success: Color::Rgb(152, 195, 121),
                error: Color::Rgb(224, 108, 117),
                warning: Color::Rgb(229, 192, 123),
                secondary: Color::Rgb(198, 120, 221),
                highlight: Color::Rgb(198, 120, 221),
            },
        }
    }

    pub fn all_themes() -> Vec<Theme> {
        vec![
            Theme::Dracula,
            Theme::Gruvbox,
            Theme::Nord,
            Theme::SolarizedDark,
            Theme::Monokai,
            Theme::OneDark,
        ]
    }
}
