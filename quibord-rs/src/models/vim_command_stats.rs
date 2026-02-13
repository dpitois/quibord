use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::models::vim_state::VimMode;

#[derive(Debug, Clone)]
pub struct VimCommandStats {
    pub commands_used: HashMap<String, u32>,
    pub mode_switches: u32,
    pub time_in_normal: Duration,
    pub time_in_insert: Duration,
    pub time_in_visual: Duration,
    pub time_in_command: Duration,
    pub time_in_search: Duration,
    pub current_mode_start: Option<Instant>,
    pub current_mode: Option<VimMode>,
}

#[allow(dead_code)]
impl VimCommandStats {
    pub fn new() -> Self {
        Self {
            commands_used: HashMap::new(),
            mode_switches: 0,
            time_in_normal: Duration::ZERO,
            time_in_insert: Duration::ZERO,
            time_in_visual: Duration::ZERO,
            time_in_command: Duration::ZERO,
            time_in_search: Duration::ZERO,
            current_mode_start: None,
            current_mode: None,
        }
    }

    pub fn record_command(&mut self, command: &str) {
        *self.commands_used.entry(command.to_string()).or_insert(0) += 1;
    }

    pub fn record_mode_switch(&mut self, new_mode: VimMode) {
        // Record time spent in previous mode
        if let (Some(start), Some(prev_mode)) = (self.current_mode_start, self.current_mode) {
            let duration = start.elapsed();
            match prev_mode {
                VimMode::Normal => self.time_in_normal += duration,
                VimMode::Insert => self.time_in_insert += duration,
                VimMode::Visual => self.time_in_visual += duration,
                VimMode::Command => self.time_in_command += duration,
                VimMode::Search => self.time_in_search += duration,
            }
        }

        // Switch to new mode
        if self.current_mode != Some(new_mode) {
            self.mode_switches += 1;
        }
        self.current_mode = Some(new_mode);
        self.current_mode_start = Some(Instant::now());
    }

    pub fn total_commands(&self) -> u32 {
        self.commands_used.values().sum()
    }

    pub fn get_most_used_commands(&self, limit: usize) -> Vec<(String, u32)> {
        let mut commands: Vec<(String, u32)> = self.commands_used.clone().into_iter().collect();
        commands.sort_by(|a, b| b.1.cmp(&a.1));
        commands.truncate(limit);
        commands
    }

    pub fn get_time_distribution(&self) -> HashMap<String, Duration> {
        // Add current mode time if active
        let mut distribution = HashMap::new();

        distribution.insert("Normal".to_string(), self.time_in_normal);
        distribution.insert("Insert".to_string(), self.time_in_insert);
        distribution.insert("Visual".to_string(), self.time_in_visual);
        distribution.insert("Command".to_string(), self.time_in_command);
        distribution.insert("Search".to_string(), self.time_in_search);

        // Add current active mode time
        if let (Some(start), Some(mode)) = (self.current_mode_start, self.current_mode) {
            let additional = start.elapsed();
            let key = format!("{:?}", mode);
            if let Some(dur) = distribution.get_mut(&key) {
                *dur += additional;
            }
        }

        distribution
    }

    pub fn reset(&mut self) {
        self.commands_used.clear();
        self.mode_switches = 0;
        self.time_in_normal = Duration::ZERO;
        self.time_in_insert = Duration::ZERO;
        self.time_in_visual = Duration::ZERO;
        self.time_in_command = Duration::ZERO;
        self.time_in_search = Duration::ZERO;
        self.current_mode_start = None;
        self.current_mode = None;
    }
}

impl Default for VimCommandStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_stats_new() {
        let stats = VimCommandStats::new();
        assert_eq!(stats.total_commands(), 0);
        assert_eq!(stats.mode_switches, 0);
    }

    #[test]
    fn test_record_command() {
        let mut stats = VimCommandStats::new();
        stats.record_command("dd");
        stats.record_command("dd");
        stats.record_command("i");

        assert_eq!(stats.total_commands(), 3);
        assert_eq!(stats.commands_used.get("dd"), Some(&2));
        assert_eq!(stats.commands_used.get("i"), Some(&1));
    }

    #[test]
    fn test_mode_switch() {
        let mut stats = VimCommandStats::new();
        stats.record_mode_switch(VimMode::Normal); // First call counts as switch from None
        stats.record_mode_switch(VimMode::Insert); // Second call is another switch

        assert_eq!(stats.mode_switches, 2);
    }

    #[test]
    fn test_most_used_commands() {
        let mut stats = VimCommandStats::new();
        stats.record_command("j");
        stats.record_command("j");
        stats.record_command("j");
        stats.record_command("k");
        stats.record_command("k");
        stats.record_command("h");

        let top = stats.get_most_used_commands(2);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0], ("j".to_string(), 3));
        assert_eq!(top[1], ("k".to_string(), 2));
    }
}
