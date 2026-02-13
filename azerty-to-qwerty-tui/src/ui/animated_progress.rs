#![allow(dead_code)]
//! Animated progress indicators
//!
//! Provides smooth animated progress bars and values.

/// An animated progress value that smoothly transitions to target
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimatedProgress {
    pub current: f32,
    pub target: f32,
    pub animation_speed: f32,
}

impl AnimatedProgress {
    /// Create a new animated progress
    ///
    /// # Arguments
    /// * `initial` - Initial value
    /// * `animation_speed` - Speed of animation (0.0 to 1.0, higher is faster)
    pub fn new(initial: f32, animation_speed: f32) -> Self {
        Self {
            current: initial,
            target: initial,
            animation_speed: animation_speed.clamp(0.0, 1.0),
        }
    }

    /// Create a new animated progress with default speed (0.1)
    pub fn default_speed(initial: f32) -> Self {
        Self::new(initial, 0.1)
    }

    /// Set the target value
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Update the current value towards target
    ///
    /// # Arguments
    /// * `delta_time` - Time elapsed since last update in seconds
    pub fn update(&mut self, delta_time: f32) {
        let diff = self.target - self.current;

        if diff.abs() < 0.001 {
            self.current = self.target;
        } else {
            // Smooth interpolation
            self.current += diff * self.animation_speed * delta_time * 60.0;
        }
    }

    /// Check if animation is complete (current == target)
    pub fn is_complete(&self) -> bool {
        (self.current - self.target).abs() < 0.001
    }

    /// Get progress as a ratio (0.0 to 1.0)
    pub fn as_ratio(&self, min: f32, max: f32) -> f32 {
        ((self.current - min) / (max - min)).clamp(0.0, 1.0)
    }

    /// Get the animated value as a percentage (0.0 to 100.0)
    pub fn as_percentage(&self) -> f32 {
        self.current * 100.0
    }

    /// Reset to zero
    pub fn reset(&mut self) {
        self.current = 0.0;
        self.target = 0.0;
    }

    /// Jump directly to target without animation
    pub fn jump_to_target(&mut self) {
        self.current = self.target;
    }
}

impl Default for AnimatedProgress {
    fn default() -> Self {
        Self::new(0.0, 0.1)
    }
}

/// Progress bar with animated fill
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimatedProgressBar {
    pub progress: AnimatedProgress,
    pub width: u16,
    pub filled_char: char,
    pub empty_char: char,
}

impl AnimatedProgressBar {
    /// Create a new progress bar
    pub fn new(width: u16) -> Self {
        Self {
            progress: AnimatedProgress::default(),
            width,
            filled_char: '█',
            empty_char: '░',
        }
    }

    /// Set the progress value (0.0 to 1.0)
    pub fn set_progress(&mut self, value: f32) {
        self.progress.set_target(value.clamp(0.0, 1.0));
    }

    /// Update the animation
    pub fn update(&mut self, delta_time: f32) {
        self.progress.update(delta_time);
    }

    /// Render the progress bar as a string
    pub fn render(&self) -> String {
        let filled = (self.progress.current * self.width as f32) as usize;
        let empty = self.width as usize - filled;

        format!(
            "{}{}",
            self.filled_char.to_string().repeat(filled),
            self.empty_char.to_string().repeat(empty)
        )
    }

    /// Check if animation is complete
    pub fn is_complete(&self) -> bool {
        self.progress.is_complete()
    }
}

impl Default for AnimatedProgressBar {
    fn default() -> Self {
        Self::new(20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_animated_progress_creation() {
        let progress = AnimatedProgress::new(0.0, 0.5);
        assert_eq!(progress.current, 0.0);
        assert_eq!(progress.target, 0.0);
        assert_eq!(progress.animation_speed, 0.5);
    }

    #[test]
    fn test_animated_progress_set_target() {
        let mut progress = AnimatedProgress::new(0.0, 0.5);
        progress.set_target(1.0);
        assert_eq!(progress.target, 1.0);
        assert_eq!(progress.current, 0.0);
    }

    #[test]
    fn test_animated_progress_update() {
        let mut progress = AnimatedProgress::new(0.0, 0.5);
        progress.set_target(1.0);

        progress.update(1.0);

        assert!(progress.current > 0.0);
        // With speed 0.5 and delta 1.0 * 60, we should get close to target
    }

    #[test]
    fn test_animated_progress_complete() {
        let mut progress = AnimatedProgress::new(0.0, 0.1);
        progress.set_target(1.0);

        assert!(!progress.is_complete());

        // Jump directly to target for test
        progress.jump_to_target();

        assert!(progress.is_complete());
        assert_eq!(progress.current, 1.0);
    }

    #[test]
    fn test_animated_progress_as_percentage() {
        let progress = AnimatedProgress::new(0.5, 0.1);
        assert_eq!(progress.as_percentage(), 50.0);
    }

    #[test]
    fn test_progress_bar_render() {
        let mut bar = AnimatedProgressBar::new(10);
        bar.set_progress(0.5);
        bar.progress.jump_to_target();

        let rendered = bar.render();
        // Note: len() returns bytes, not chars for Unicode
        assert_eq!(rendered.chars().count(), 10);
        assert!(rendered.contains('█'));
        assert!(rendered.contains('░'));
    }

    #[test]
    fn test_progress_bar_clamping() {
        let mut bar = AnimatedProgressBar::new(10);
        bar.set_progress(1.5); // Above 1.0
        bar.progress.jump_to_target();

        assert_eq!(bar.progress.current, 1.0);
    }
}
