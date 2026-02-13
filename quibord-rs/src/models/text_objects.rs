use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub enum TextObject {
    // Words
    InnerWord,  // iw
    AroundWord, // aw

    // Quotes
    InnerDoubleQuote,  // i"
    AroundDoubleQuote, // a"
    InnerSingleQuote,  // i'
    AroundSingleQuote, // a'
    InnerBacktick,     // i`
    AroundBacktick,    // a`

    // Parentheses
    InnerParen,    // i(
    AroundParen,   // a(
    InnerBracket,  // i[
    AroundBracket, // a[
    InnerBrace,    // i{
    AroundBrace,   // a{
    InnerAngle,    // i<
    AroundAngle,   // a<

    // Tags
    InnerTag,  // it
    AroundTag, // at
}

impl TextObject {
    pub fn from_chars(first: char, second: char) -> Option<Self> {
        match (first, second) {
            ('i', 'w') => Some(TextObject::InnerWord),
            ('a', 'w') => Some(TextObject::AroundWord),
            ('i', '"') => Some(TextObject::InnerDoubleQuote),
            ('a', '"') => Some(TextObject::AroundDoubleQuote),
            ('i', '\'') => Some(TextObject::InnerSingleQuote),
            ('a', '\'') => Some(TextObject::AroundSingleQuote),
            ('i', '`') => Some(TextObject::InnerBacktick),
            ('a', '`') => Some(TextObject::AroundBacktick),
            ('i', '(') | ('i', ')') => Some(TextObject::InnerParen),
            ('a', '(') | ('a', ')') => Some(TextObject::AroundParen),
            ('i', '[') | ('i', ']') => Some(TextObject::InnerBracket),
            ('a', '[') | ('a', ']') => Some(TextObject::AroundBracket),
            ('i', '{') | ('i', '}') => Some(TextObject::InnerBrace),
            ('a', '{') | ('a', '}') => Some(TextObject::AroundBrace),
            ('i', '<') | ('i', '>') => Some(TextObject::InnerAngle),
            ('a', '<') | ('a', '>') => Some(TextObject::AroundAngle),
            ('i', 't') => Some(TextObject::InnerTag),
            ('a', 't') => Some(TextObject::AroundTag),
            _ => None,
        }
    }

    pub fn get_delimiters(&self) -> Option<(char, char)> {
        match self {
            TextObject::InnerParen | TextObject::AroundParen => Some(('(', ')')),
            TextObject::InnerBracket | TextObject::AroundBracket => Some(('[', ']')),
            TextObject::InnerBrace | TextObject::AroundBrace => Some(('{', '}')),
            TextObject::InnerAngle | TextObject::AroundAngle => Some(('<', '>')),
            TextObject::InnerDoubleQuote | TextObject::AroundDoubleQuote => Some(('"', '"')),
            TextObject::InnerSingleQuote | TextObject::AroundSingleQuote => Some(('\'', '\'')),
            TextObject::InnerBacktick | TextObject::AroundBacktick => Some(('`', '`')),
            _ => None,
        }
    }

    pub fn is_around(&self) -> bool {
        matches!(
            self,
            TextObject::AroundWord
                | TextObject::AroundDoubleQuote
                | TextObject::AroundSingleQuote
                | TextObject::AroundBacktick
                | TextObject::AroundParen
                | TextObject::AroundBracket
                | TextObject::AroundBrace
                | TextObject::AroundAngle
                | TextObject::AroundTag
        )
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TextObjectRange {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub includes_delimiters: bool,
}

#[allow(dead_code)]
impl TextObjectRange {
    pub fn find(
        content: &[String],
        cursor_line: usize,
        cursor_col: usize,
        obj: TextObject,
    ) -> Option<Self> {
        match obj {
            TextObject::InnerWord | TextObject::AroundWord => {
                Self::find_word(content, cursor_line, cursor_col, obj.is_around())
            }
            _ if obj.get_delimiters().is_some() => {
                let (open, close) = obj.get_delimiters().unwrap();
                Self::find_delimited(
                    content,
                    cursor_line,
                    cursor_col,
                    open,
                    close,
                    obj.is_around(),
                )
            }
            _ => None,
        }
    }

    fn find_word(content: &[String], line: usize, col: usize, include_space: bool) -> Option<Self> {
        if line >= content.len() {
            return None;
        }

        let line_content = &content[line];
        let chars: Vec<char> = line_content.chars().collect();

        if col >= chars.len() {
            return None;
        }

        // Find word boundaries
        let mut start = col;
        let mut end = col;

        // Move backward to start of word
        while start > 0 && Self::is_word_char(chars[start - 1]) {
            start -= 1;
        }

        // Move forward to end of word
        while end < chars.len() && Self::is_word_char(chars[end]) {
            end += 1;
        }

        // Include trailing space for 'aw'
        if include_space && end < chars.len() && chars[end] == ' ' {
            end += 1;
        }

        Some(Self {
            start_line: line,
            start_col: start,
            end_line: line,
            end_col: end,
            includes_delimiters: include_space,
        })
    }

    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    fn find_delimited(
        content: &[String],
        line: usize,
        col: usize,
        open: char,
        close: char,
        include_delimiters: bool,
    ) -> Option<Self> {
        // For quotes, we need to find the pair surrounding the cursor
        // First, find all occurrences of both delimiters
        let mut pairs: Vec<(usize, usize, usize, usize)> = Vec::new(); // (start_line, start_col, end_line, end_col)

        let is_same_delim = open == close;

        for (l_idx, line_content) in content.iter().enumerate() {
            let chars: Vec<char> = line_content.chars().collect();
            let mut i = 0;

            while i < chars.len() {
                if chars[i] == open {
                    if is_same_delim {
                        // For quotes and similar same-char delimiters
                        // Just find the next occurrence
                        if let Some(j) = chars[i + 1..].iter().position(|&c| c == close) {
                            let end_pos = i + 1 + j;
                            pairs.push((l_idx, i, l_idx, end_pos));
                            i = end_pos + 1;
                            continue;
                        }
                    } else {
                        // Find matching close for different delimiters like (), {}, []
                        let mut depth = 1;
                        let mut j = i + 1;

                        while j < chars.len() && depth > 0 {
                            if chars[j] == open {
                                depth += 1;
                            } else if chars[j] == close {
                                depth -= 1;
                            }
                            j += 1;
                        }

                        if depth == 0 {
                            pairs.push((l_idx, i, l_idx, j - 1));
                        }
                    }
                }
                i += 1;
            }
        }

        // Find the pair that contains the cursor
        let mut best_match: Option<(usize, usize, usize, usize)> = None;

        for (start_l, start_c, end_l, end_c) in pairs {
            // Check if cursor is within or adjacent to this pair
            let cursor_in_range = if line >= start_l && line <= end_l {
                if start_l == end_l {
                    // Same line: cursor between delimiters
                    line == start_l && col > start_c && col <= end_c
                } else {
                    // Multi-line: cursor in range
                    (line > start_l || (line == start_l && col > start_c))
                        && (line < end_l || (line == end_l && col <= end_c))
                }
            } else {
                false
            };

            if cursor_in_range {
                best_match = Some((start_l, start_c, end_l, end_c));
                break;
            }
        }

        if let Some((start_l, start_c, end_l, end_c)) = best_match {
            let (final_start_col, final_end_col) = if include_delimiters {
                (start_c, end_c + 1)
            } else {
                (start_c + 1, end_c)
            };

            Some(Self {
                start_line: start_l,
                start_col: final_start_col,
                end_line: end_l,
                end_col: final_end_col,
                includes_delimiters: include_delimiters,
            })
        } else {
            None
        }
    }

    pub fn get_text(&self, content: &[String]) -> String {
        if self.start_line == self.end_line {
            let line = &content[self.start_line];
            line.chars()
                .skip(self.start_col)
                .take(self.end_col.saturating_sub(self.start_col))
                .collect()
        } else {
            let mut result = String::new();
            #[allow(clippy::needless_range_loop)]
            for line_idx in self.start_line..=self.end_line {
                let line = &content[line_idx];
                let start = if line_idx == self.start_line {
                    self.start_col
                } else {
                    0
                };
                let end = if line_idx == self.end_line {
                    self.end_col
                } else {
                    line.len()
                };

                if start < line.len() && end <= line.len() {
                    result.push_str(&line[start..end]);
                }
                if line_idx != self.end_line {
                    result.push('\n');
                }
            }
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_inner_word() {
        let content = vec!["function calculateSum(a, b) {".to_string()];
        let range = TextObjectRange::find(&content, 0, 12, TextObject::InnerWord).unwrap();
        assert_eq!(range.start_col, 9);
        assert_eq!(range.end_col, 21);
    }

    #[test]
    fn test_find_inner_quotes() {
        let content = vec!["const message = \"Hello World\";".to_string()];
        let range = TextObjectRange::find(&content, 0, 20, TextObject::InnerDoubleQuote).unwrap();
        assert_eq!(range.start_col, 17);
        assert_eq!(range.end_col, 28);
    }

    #[test]
    fn test_find_around_quotes() {
        let content = vec!["const message = \"Hello World\";".to_string()];
        let range = TextObjectRange::find(&content, 0, 20, TextObject::AroundDoubleQuote).unwrap();
        assert_eq!(range.start_col, 16);
        assert_eq!(range.end_col, 29);
    }
}
