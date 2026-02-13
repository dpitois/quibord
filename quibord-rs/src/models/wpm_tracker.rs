use std::time::{Duration, Instant};

/// Tracks typing speed in Words Per Minute (WPM)
///
/// WPM is calculated using the standard formula:
/// WPM = (characters / 5) / (time in minutes)
///
/// The tracker uses debouncing to avoid excessive recalculations,
/// updating at most once every 500ms.
#[derive(Debug, Clone)]
pub struct WpmTracker {
    start_time: Option<Instant>,
    chars_typed: usize,
    last_wpm: f64,
    last_update: Option<Instant>,
}

#[allow(dead_code)]
impl WpmTracker {
    /// Creates a new WPM tracker with no session started
    ///
    /// # Example
    /// ```
    /// let tracker = WpmTracker::new();
    /// ```
    pub fn new() -> Self {
        Self {
            start_time: None,
            chars_typed: 0,
            last_wpm: 0.0,
            last_update: None,
        }
    }

    pub fn start(&mut self) {
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }
    }

    pub fn record_char(&mut self) {
        self.start();
        self.chars_typed += 1;
        self.update_wpm();
    }

    pub fn record_chars(&mut self, count: usize) {
        self.start();
        self.chars_typed += count;
        self.update_wpm();
    }

    fn update_wpm(&mut self) {
        let now = Instant::now();

        // Update WPM every 500ms or if it's the first update
        if self
            .last_update
            .is_none_or(|last| now.duration_since(last).as_millis() >= 500)
        {
            self.last_wpm = self.calculate_current_wpm();
            self.last_update = Some(now);
        }
    }

    fn calculate_current_wpm(&self) -> f64 {
        if let Some(start) = self.start_time {
            let elapsed = start.elapsed().as_secs_f64();
            if elapsed > 0.0 {
                // WPM = (chars / 5) / (minutes)
                let words = self.chars_typed as f64 / 5.0;
                let minutes = elapsed / 60.0;
                return words / minutes;
            }
        }
        0.0
    }

    pub fn current_wpm(&self) -> f64 {
        // Return cached WPM if recent, otherwise recalculate
        if let Some(last) = self.last_update {
            if last.elapsed().as_secs() < 2 {
                return self.last_wpm;
            }
        }
        self.calculate_current_wpm()
    }

    pub fn total_chars(&self) -> usize {
        self.chars_typed
    }

    pub fn elapsed_time(&self) -> Duration {
        self.start_time
            .map(|start| start.elapsed())
            .unwrap_or(Duration::ZERO)
    }

    pub fn reset(&mut self) {
        self.start_time = None;
        self.chars_typed = 0;
        self.last_wpm = 0.0;
        self.last_update = None;
    }
}

impl Default for WpmTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_wpm_tracker_new() {
        let tracker = WpmTracker::new();
        assert_eq!(tracker.current_wpm(), 0.0);
        assert_eq!(tracker.total_chars(), 0);
    }

    #[test]
    fn test_wpm_tracker_records_chars() {
        let mut tracker = WpmTracker::new();
        tracker.record_chars(10);
        assert_eq!(tracker.total_chars(), 10);
    }

    #[test]
    fn test_wpm_calculation() {
        let mut tracker = WpmTracker::new();
        tracker.start();

        // Simulate typing 60 characters (12 words) in 1 second
        // WPM should be 12 * 60 = 720 (but we'll check it's > 0)
        tracker.record_chars(60);

        // Give it a moment to have elapsed time
        thread::sleep(Duration::from_millis(100));

        let wpm = tracker.current_wpm();
        assert!(wpm > 0.0, "WPM should be greater than 0");
    }

    #[test]
    fn test_wpm_reset() {
        let mut tracker = WpmTracker::new();
        tracker.record_chars(100);
        tracker.reset();

        assert_eq!(tracker.total_chars(), 0);
        assert_eq!(tracker.current_wpm(), 0.0);
    }
}
