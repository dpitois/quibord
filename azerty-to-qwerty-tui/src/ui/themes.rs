pub use crate::config::{Theme, ThemeColors};

pub fn get_theme_colors(theme_name: &str) -> ThemeColors {
    Theme::from_str(theme_name).colors()
}
