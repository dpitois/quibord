// Widgets module
pub mod keyboard;
pub mod typing_area;
pub mod vim_cheatsheet;
pub mod vim_content;

pub use keyboard::{get_azerty_equivalent, KeyboardWidget};
pub use typing_area::TypingArea;
pub use vim_cheatsheet::VimCheatsheet;
pub use vim_content::VimContentWidget;
