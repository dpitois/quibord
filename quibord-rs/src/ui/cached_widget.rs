#![allow(dead_code)]
//! Cached widget optimization
//!
//! This module provides a caching mechanism for expensive-to-render widgets.
//! When a widget's input parameters haven't changed, the cached render is used
//! instead of re-rendering.

use std::hash::{Hash, Hasher};

/// A cached widget that only re-renders when its hash changes
pub struct CachedWidget<T> {
    cache: Option<(T, u64)>,
}

impl<T> CachedWidget<T> {
    /// Create a new cached widget with no initial cache
    pub fn new() -> Self {
        Self { cache: None }
    }

    /// Get the cached widget or render a new one if the hash has changed
    ///
    /// # Arguments
    /// * `hash` - A hash representing the current state of inputs
    /// * `render_fn` - A function that renders the widget
    ///
    /// # Returns
    /// A reference to the cached or newly rendered widget
    pub fn get_or_render<F>(&mut self, hash: u64, render_fn: F) -> &T
    where
        F: FnOnce() -> T,
    {
        let needs_render = match &self.cache {
            Some((_, cached_hash)) => *cached_hash != hash,
            None => true,
        };

        if needs_render {
            let widget = render_fn();
            self.cache = Some((widget, hash));
        }

        &self.cache.as_ref().unwrap().0
    }

    /// Clear the cache, forcing a re-render on next get_or_render
    pub fn clear_cache(&mut self) {
        self.cache = None;
    }

    /// Check if a cached value exists
    pub fn has_cache(&self) -> bool {
        self.cache.is_some()
    }
}

impl<T> Default for CachedWidget<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Compute a hash from a slice of hashable items
pub fn compute_hash<H: Hash>(items: &[H]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for item in items {
        item.hash(&mut hasher);
    }
    hasher.finish()
}

/// Compute a hash from a single hashable value
pub fn compute_single_hash<H: Hash>(item: &H) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    item.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cached_widget_caches_on_same_hash() {
        let mut cached = CachedWidget::new();
        let mut render_count = 0;

        // First render
        let result1 = cached.get_or_render(123, || {
            render_count += 1;
            "widget"
        });
        assert_eq!(*result1, "widget");
        assert_eq!(render_count, 1);

        // Same hash - should use cache
        let result2 = cached.get_or_render(123, || {
            render_count += 1;
            "different"
        });
        assert_eq!(*result2, "widget"); // Still the cached value
        assert_eq!(render_count, 1); // No new render
    }

    #[test]
    fn test_cached_widget_renders_on_different_hash() {
        let mut cached = CachedWidget::new();
        let mut render_count = 0;

        // First render
        cached.get_or_render(123, || {
            render_count += 1;
            "first"
        });
        assert_eq!(render_count, 1);

        // Different hash - should re-render
        let result = cached.get_or_render(456, || {
            render_count += 1;
            "second"
        });
        assert_eq!(*result, "second");
        assert_eq!(render_count, 2);
    }

    #[test]
    fn test_cached_widget_clear_cache() {
        let mut cached = CachedWidget::new();

        cached.get_or_render(123, || "widget");
        assert!(cached.has_cache());

        cached.clear_cache();
        assert!(!cached.has_cache());
    }

    #[test]
    fn test_compute_hash() {
        let hash1 = compute_hash(&[1, 2, 3]);
        let hash2 = compute_hash(&[1, 2, 3]);
        let hash3 = compute_hash(&[1, 2, 4]);

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }
}
