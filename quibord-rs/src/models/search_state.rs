use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchState {
    pub pattern: String,
    pub matches: Vec<(usize, usize)>,
    pub current_match: usize,
    pub is_searching: bool,
}

#[allow(dead_code)]
impl SearchState {
    pub fn new() -> Self {
        Self {
            pattern: String::new(),
            matches: Vec::new(),
            current_match: 0,
            is_searching: false,
        }
    }

    pub fn start_search(&mut self) {
        self.pattern.clear();
        self.is_searching = true;
        self.matches.clear();
        self.current_match = 0;
    }

    pub fn add_char(&mut self, c: char) {
        self.pattern.push(c);
    }

    pub fn remove_last_char(&mut self) {
        self.pattern.pop();
    }

    pub fn execute_search(&mut self, content: &[String]) {
        self.matches.clear();

        for (line_idx, line) in content.iter().enumerate() {
            let mut search_start = 0;
            while search_start < line.len() {
                if let Some(pos) = line[search_start..].find(&self.pattern) {
                    let actual_pos = search_start + pos;
                    self.matches.push((line_idx, actual_pos));
                    search_start = actual_pos + self.pattern.len();
                } else {
                    break;
                }
            }
        }

        self.is_searching = false;
        self.current_match = 0;
    }

    pub fn cancel_search(&mut self) {
        self.is_searching = false;
        self.pattern.clear();
    }

    pub fn next_match(&mut self) -> Option<(usize, usize)> {
        if self.matches.is_empty() {
            return None;
        }
        self.current_match = (self.current_match + 1) % self.matches.len();
        Some(self.matches[self.current_match])
    }

    pub fn prev_match(&mut self) -> Option<(usize, usize)> {
        if self.matches.is_empty() {
            return None;
        }
        if self.current_match == 0 {
            self.current_match = self.matches.len() - 1;
        } else {
            self.current_match -= 1;
        }
        Some(self.matches[self.current_match])
    }

    pub fn get_current_match(&self) -> Option<(usize, usize)> {
        self.matches.get(self.current_match).copied()
    }

    pub fn has_matches(&self) -> bool {
        !self.matches.is_empty()
    }

    pub fn get_match_count(&self) -> usize {
        self.matches.len()
    }
}

impl Default for SearchState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_basic() {
        let mut search = SearchState::new();
        let content = vec!["hello world".to_string(), "world of rust".to_string()];

        search.start_search();
        search.add_char('w');
        search.add_char('o');
        search.add_char('r');
        search.add_char('l');
        search.add_char('d');

        search.execute_search(&content);

        assert_eq!(search.get_match_count(), 2);
        assert_eq!(search.get_current_match(), Some((0, 6)));
    }

    #[test]
    fn test_search_navigation() {
        let mut search = SearchState::new();
        let content = vec!["foo bar foo".to_string()];

        search.start_search();
        search.pattern = "foo".to_string();
        search.execute_search(&content);

        assert_eq!(search.get_current_match(), Some((0, 0)));
        assert_eq!(search.next_match(), Some((0, 8)));
        assert_eq!(search.next_match(), Some((0, 0))); // wrap around
        assert_eq!(search.prev_match(), Some((0, 8)));
    }

    #[test]
    fn test_search_no_matches() {
        let mut search = SearchState::new();
        let content = vec!["hello".to_string()];

        search.start_search();
        search.pattern = "xyz".to_string();
        search.execute_search(&content);

        assert_eq!(search.get_match_count(), 0);
        assert_eq!(search.get_current_match(), None);
    }
}
