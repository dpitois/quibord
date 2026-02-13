#![allow(dead_code)]
//! Toast notification system
//!
//! Provides temporary popup notifications that disappear after a duration.

use std::time::{Duration, Instant};

/// A toast notification that displays temporarily
#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub duration: Duration,
    pub created_at: Instant,
    pub toast_type: ToastType,
}

/// Type of toast notification (affects styling)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToastType {
    Info,
    Success,
    Warning,
    Error,
}

impl Toast {
    /// Create a new toast notification
    ///
    /// # Arguments
    /// * `message` - The message to display
    /// * `duration` - How long to show the toast
    /// * `toast_type` - The type of toast (affects styling)
    pub fn new(message: impl Into<String>, duration: Duration, toast_type: ToastType) -> Self {
        Self {
            message: message.into(),
            duration,
            created_at: Instant::now(),
            toast_type,
        }
    }

    /// Create a success toast with default duration (3 seconds)
    pub fn success(message: impl Into<String>) -> Self {
        Self::new(message, Duration::from_secs(3), ToastType::Success)
    }

    /// Create an error toast with default duration (5 seconds)
    pub fn error(message: impl Into<String>) -> Self {
        Self::new(message, Duration::from_secs(5), ToastType::Error)
    }

    /// Create an info toast with default duration (3 seconds)
    pub fn info(message: impl Into<String>) -> Self {
        Self::new(message, Duration::from_secs(3), ToastType::Info)
    }

    /// Check if the toast has expired
    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed() >= self.duration
    }

    /// Get remaining time before expiration
    pub fn remaining(&self) -> Duration {
        self.duration.saturating_sub(self.created_at.elapsed())
    }

    /// Get the progress ratio (0.0 to 1.0, where 1.0 is fully expired)
    pub fn progress(&self) -> f32 {
        let elapsed = self.created_at.elapsed().as_secs_f32();
        let total = self.duration.as_secs_f32();
        (elapsed / total).min(1.0)
    }
}

/// Manager for multiple toast notifications
#[derive(Debug, Default)]
pub struct ToastManager {
    toasts: Vec<Toast>,
}

impl ToastManager {
    /// Create a new toast manager
    pub fn new() -> Self {
        Self { toasts: Vec::new() }
    }

    /// Add a toast to the manager
    pub fn add(&mut self, toast: Toast) {
        self.toasts.push(toast);
    }

    /// Remove expired toasts
    pub fn cleanup_expired(&mut self) {
        self.toasts.retain(|t| !t.is_expired());
    }

    /// Get all active (non-expired) toasts
    pub fn active_toasts(&self) -> &[Toast] {
        &self.toasts
    }

    /// Check if there are any active toasts
    pub fn has_active_toasts(&self) -> bool {
        !self.toasts.is_empty()
    }

    /// Clear all toasts
    pub fn clear(&mut self) {
        self.toasts.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_toast_creation() {
        let toast = Toast::success("Test message");
        assert_eq!(toast.message, "Test message");
        assert_eq!(toast.toast_type, ToastType::Success);
        assert!(!toast.is_expired());
    }

    #[test]
    fn test_toast_expiration() {
        let toast = Toast::new("Quick", Duration::from_millis(50), ToastType::Info);

        assert!(!toast.is_expired());
        thread::sleep(Duration::from_millis(60));
        assert!(toast.is_expired());
    }

    #[test]
    fn test_toast_progress() {
        let toast = Toast::new("Test", Duration::from_secs(10), ToastType::Info);

        let progress = toast.progress();
        assert!(progress >= 0.0 && progress < 0.1); // Should be near 0 just after creation
    }

    #[test]
    fn test_toast_manager() {
        let mut manager = ToastManager::new();

        manager.add(Toast::success("Test"));
        assert!(manager.has_active_toasts());

        manager.clear();
        assert!(!manager.has_active_toasts());
    }

    #[test]
    fn test_toast_manager_cleanup() {
        let mut manager = ToastManager::new();

        manager.add(Toast::new(
            "Quick",
            Duration::from_millis(1),
            ToastType::Info,
        ));

        thread::sleep(Duration::from_millis(10));
        manager.cleanup_expired();

        assert!(!manager.has_active_toasts());
    }
}
