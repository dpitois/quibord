use crate::models::vim_state::VimMode;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};

pub struct VimCheatsheet;

impl VimCheatsheet {
    pub fn render_compact(area: Rect, buf: &mut Buffer, mode: VimMode) {
        let text = match mode {
            VimMode::Normal => "hjkl:nav | i:insert | v:visual | ::command | w/b/e:words",
            VimMode::Insert => "ESC:normal | Type to insert",
            VimMode::Visual => "ESC:normal | d:delete | y:yank | c:change",
            VimMode::Command => "ESC:cancel | Enter:execute",
        };

        buf.set_string(area.x, area.y, text, Style::default().fg(Color::Cyan));
    }

    pub fn render_expanded(area: Rect, buf: &mut Buffer) {
        let help_text = r#"
NORMAL MODE:
  h j k l     Move cursor left/down/up/right
  w           Jump to next word
  b           Jump to previous word
  e           Jump to end of word
  0 $         Jump to start/end of line
  gg G        Jump to start/end of file
  i           Enter insert mode
  a           Enter insert mode after cursor
  v           Enter visual mode
  :           Enter command mode
  u           Undo
  Ctrl+r      Redo

INSERT MODE:
  ESC         Return to normal mode

COMMAND MODE:
  :q          Quit
  :w          Save
  :number     Go to line number
"#;

        for (idx, line) in help_text.lines().enumerate() {
            let y = area.y + idx as u16;
            if y < area.bottom() {
                buf.set_string(area.x, y, line, Style::default().fg(Color::Gray));
            }
        }
    }
}
