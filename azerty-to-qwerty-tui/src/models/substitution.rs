use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Substitution {
    pub old: String,
    pub new: String,
    pub global: bool,
    pub line_start: Option<usize>,
    pub line_end: Option<usize>,
}

impl Substitution {
    pub fn new() -> Self {
        Self {
            old: String::new(),
            new: String::new(),
            global: false,
            line_start: None,
            line_end: None,
        }
    }

    pub fn parse(cmd: &str) -> Option<Self> {
        let cmd = cmd.trim();

        // Find the position where 's' or 'substitute' starts
        // This separates the range from the substitution command
        let s_pos = cmd
            .find("substitute")
            .or_else(|| cmd.find("s/"))
            .or_else(|| {
                // Look for standalone 's' followed by non-alphabetic char
                cmd.find("s").filter(|&pos| {
                    if pos + 1 >= cmd.len() {
                        false
                    } else {
                        let next = cmd.chars().nth(pos + 1).unwrap();
                        !next.is_ascii_alphabetic() || next == '/'
                    }
                })
            });

        let s_pos = s_pos?;

        // Extract range (everything before 's')
        let range_str = &cmd[..s_pos].trim();
        let rest = &cmd[s_pos..];

        // Must start with 's' or 'substitute'
        let rest = rest.trim_start();
        if !rest.starts_with('s') {
            return None;
        }

        let rest = if rest.starts_with("substitute") {
            &rest["substitute".len()..]
        } else {
            &rest[1..] // Skip 's'
        };

        let rest = rest.trim_start();

        // Find delimiter
        let delimiter = rest.chars().next()?;
        let rest = &rest[1..];

        // Split by delimiter
        let parts: Vec<&str> = rest.split(delimiter).collect();
        if parts.len() < 2 {
            return None;
        }

        let old = parts[0].to_string();
        let new = parts[1].to_string();
        let global = parts.get(2).map(|&s| s.contains('g')).unwrap_or(false);

        // Parse line range
        let range_str = range_str.trim();
        let (line_start, line_end) = if range_str == "%" {
            (Some(0), None) // Whole file
        } else if range_str.is_empty() {
            (None, None) // Current line only
        } else if range_str.contains(',') {
            let parts: Vec<&str> = range_str.split(',').collect();
            let start = parts[0].parse::<usize>().ok().map(|n| n.saturating_sub(1));
            let end = parts[1].parse::<usize>().ok().map(|n| n.saturating_sub(1));
            (start, end)
        } else if let Ok(num) = range_str.parse::<usize>() {
            let line = num.saturating_sub(1);
            (Some(line), Some(line))
        } else {
            (None, None)
        };

        Some(Self {
            old,
            new,
            global,
            line_start,
            line_end,
        })
    }

    pub fn execute(&self, content: &mut [String], current_line: usize) -> usize {
        let start_line = self.line_start.unwrap_or(current_line);
        let end_line = self.line_end.unwrap_or_else(|| {
            self.line_start
                .map(|_| current_line)
                .unwrap_or(current_line)
        });

        let mut total_replacements = 0;

        for (idx, line) in content.iter_mut().enumerate() {
            if idx < start_line || idx > end_line {
                continue;
            }

            if self.global {
                let count = line.matches(&self.old).count();
                *line = line.replace(&self.old, &self.new);
                total_replacements += count;
            } else {
                if let Some(pos) = line.find(&self.old) {
                    line.replace_range(pos..pos + self.old.len(), &self.new);
                    total_replacements += 1;
                }
            }
        }

        total_replacements
    }
}

impl Default for Substitution {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_substitution() {
        let sub = Substitution::parse("s/foo/bar/").unwrap();
        assert_eq!(sub.old, "foo");
        assert_eq!(sub.new, "bar");
        assert!(!sub.global);
    }

    #[test]
    fn test_parse_global_substitution() {
        let sub = Substitution::parse("s/foo/bar/g").unwrap();
        assert_eq!(sub.old, "foo");
        assert_eq!(sub.new, "bar");
        assert!(sub.global);
    }

    #[test]
    fn test_parse_with_line_range() {
        let sub = Substitution::parse("1,5s/old/new/").unwrap();
        assert_eq!(sub.old, "old");
        assert_eq!(sub.new, "new");
        assert_eq!(sub.line_start, Some(0));
        assert_eq!(sub.line_end, Some(4));
    }

    #[test]
    fn test_parse_whole_file() {
        let sub = Substitution::parse("%s/var/const/g").unwrap();
        assert_eq!(sub.old, "var");
        assert_eq!(sub.new, "const");
        assert!(sub.global);
    }

    #[test]
    fn test_execute_basic() {
        let mut content = vec!["hello world".to_string(), "world of rust".to_string()];

        let sub = Substitution {
            old: "world".to_string(),
            new: "universe".to_string(),
            global: false,
            line_start: None,
            line_end: None,
        };

        let count = sub.execute(&mut content, 0);
        assert_eq!(count, 1);
        assert_eq!(content[0], "hello universe");
        assert_eq!(content[1], "world of rust"); // unchanged
    }

    #[test]
    fn test_execute_global() {
        let mut content = vec!["foo bar foo".to_string()];

        let sub = Substitution {
            old: "foo".to_string(),
            new: "baz".to_string(),
            global: true,
            line_start: None,
            line_end: None,
        };

        let count = sub.execute(&mut content, 0);
        assert_eq!(count, 2);
        assert_eq!(content[0], "baz bar baz");
    }
}
