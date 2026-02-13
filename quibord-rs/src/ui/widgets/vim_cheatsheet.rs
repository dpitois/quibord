use crate::models::vim_state::VimMode;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};

pub struct VimCheatsheet;

#[allow(dead_code)]
impl VimCheatsheet {
    pub fn render_compact(area: Rect, buf: &mut Buffer, mode: VimMode) {
        let text = match mode {
            VimMode::Normal => {
                "hjkl:nav | iIaAoO:insert | ciw:change | dd:del | yy:yank | p:paste | u:undo | /:search | q:@:macro"
            }
            VimMode::Insert => "ESC:normal | Type to insert",
            VimMode::Visual => "ESC:normal | d:delete | y:yank | c:change",
            VimMode::Command => "ESC:cancel | Enter:execute | :s/old/new/g",
            VimMode::Search => "ESC:cancel | Enter:search | Type pattern",
        };

        buf.set_string(area.x, area.y, text, Style::default().fg(Color::Cyan));
    }

    pub fn render_expanded(area: Rect, buf: &mut Buffer) {
        let help_text = r#"
NORMAL MODE:
  h j k l     Move cursor left/down/up/right
  w b e       Jump to next/prev/end of word
  0 $         Jump to start/end of line
  gg G        Jump to start/end of file

INSERT MODES:
  i           Insert at cursor
  I           Insert at start of line
  a           Append after cursor
  A           Append at end of line
  o           Open new line below
  O           Open new line above

EDITING:
  x           Delete character
  dd          Delete line
  dw          Delete word
  d$          Delete to end of line
  D           Delete to end of line
  r           Replace character
  cw          Change word
  cc          Change line
  C           Change to end of line

TEXT OBJECTS:
  iw/aw       Inner/Around word (ciw, daw)
  i"/a"       Inner/Around quotes (ci", da")
  i'/a'       Inner/Around single quotes
  i(/a(       Inner/Around parentheses (ci(, di))
  i{/a{       Inner/Around braces (ci{, di})
  i[/a[       Inner/Around brackets

COPY/PASTE:
  yy          Yank (copy) line
  yw          Yank word
  p           Paste after
  P           Paste before

UNDO/REDO:
  u           Undo
  Ctrl+r      Redo
  .           Repeat last change

MODES:
  v           Visual mode
  :           Command mode
  ESC         Return to normal mode

SEARCH:
  /pattern    Search forward for pattern
  n           Next match
  N           Previous match

MACROS:
  qa          Start recording macro to register 'a'
  q           Stop recording
  @a          Play macro from register 'a'

SUBSTITUTION:
  :s/old/new/      Replace first occurrence on current line
  :s/old/new/g     Replace all on current line
  :%s/old/new/g    Replace all in file
  :5,10s/old/new/  Replace on lines 5-10

COMMANDS:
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
