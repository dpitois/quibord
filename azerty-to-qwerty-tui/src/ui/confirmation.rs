#![allow(dead_code)]
//! Confirmation dialog system
//!
//! Provides modal confirmation dialogs for user actions.

/// A confirmation dialog with yes/no options
#[derive(Debug)]
pub struct ConfirmationDialog {
    pub message: String,
    pub title: String,
    pub confirmed: bool,
    pub cancelled: bool,
}

impl ConfirmationDialog {
    /// Create a new confirmation dialog
    ///
    /// # Arguments
    /// * `title` - The dialog title
    /// * `message` - The message/question to display
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            confirmed: false,
            cancelled: false,
        }
    }

    /// Create a confirmation dialog for quitting the application
    pub fn quit() -> Self {
        Self::new(
            "Quit Application",
            "Are you sure you want to quit? Any unsaved progress will be lost.",
        )
    }

    /// Create a confirmation dialog for resetting progress
    pub fn reset_progress() -> Self {
        Self::new(
            "Reset Progress",
            "Are you sure you want to reset your progress? This action cannot be undone.",
        )
    }

    /// Create a confirmation dialog for deleting a file
    pub fn delete_file(filename: impl AsRef<str>) -> Self {
        Self::new(
            "Delete File",
            format!("Are you sure you want to delete '{}'?", filename.as_ref()),
        )
    }

    /// Confirm the action
    pub fn confirm(&mut self) {
        self.confirmed = true;
        self.cancelled = false;
    }

    /// Cancel the action
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.confirmed = false;
    }

    /// Check if the action was confirmed
    pub fn is_confirmed(&self) -> bool {
        self.confirmed
    }

    /// Check if the dialog was cancelled
    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }

    /// Check if the dialog is still pending (neither confirmed nor cancelled)
    pub fn is_pending(&self) -> bool {
        !self.confirmed && !self.cancelled
    }
}

/// Manager for handling multiple dialogs
#[derive(Debug, Default)]
pub struct DialogManager {
    dialogs: Vec<ConfirmationDialog>,
}

impl DialogManager {
    /// Create a new dialog manager
    pub fn new() -> Self {
        Self {
            dialogs: Vec::new(),
        }
    }

    /// Show a confirmation dialog
    pub fn show(&mut self, dialog: ConfirmationDialog) {
        self.dialogs.push(dialog);
    }

    /// Get the current active dialog (most recent)
    pub fn current_dialog(&mut self) -> Option<&mut ConfirmationDialog> {
        self.dialogs.last_mut()
    }

    /// Check if there's an active dialog
    pub fn has_active_dialog(&self) -> bool {
        !self.dialogs.is_empty()
    }

    /// Close the current dialog (remove it from the stack)
    pub fn close_current(&mut self) {
        self.dialogs.pop();
    }

    /// Close all dialogs
    pub fn close_all(&mut self) {
        self.dialogs.clear();
    }

    /// Get the number of pending dialogs
    pub fn pending_count(&self) -> usize {
        self.dialogs.iter().filter(|d| d.is_pending()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confirmation_dialog_creation() {
        let dialog = ConfirmationDialog::new("Title", "Message");
        assert_eq!(dialog.title, "Title");
        assert_eq!(dialog.message, "Message");
        assert!(dialog.is_pending());
    }

    #[test]
    fn test_confirmation_dialog_confirm() {
        let mut dialog = ConfirmationDialog::quit();

        assert!(dialog.is_pending());

        dialog.confirm();
        assert!(dialog.is_confirmed());
        assert!(!dialog.is_cancelled());
        assert!(!dialog.is_pending());
    }

    #[test]
    fn test_confirmation_dialog_cancel() {
        let mut dialog = ConfirmationDialog::quit();

        dialog.cancel();
        assert!(dialog.is_cancelled());
        assert!(!dialog.is_confirmed());
        assert!(!dialog.is_pending());
    }

    #[test]
    fn test_dialog_manager() {
        let mut manager = DialogManager::new();

        assert!(!manager.has_active_dialog());

        manager.show(ConfirmationDialog::quit());
        assert!(manager.has_active_dialog());

        manager.close_current();
        assert!(!manager.has_active_dialog());
    }

    #[test]
    fn test_dialog_manager_multiple() {
        let mut manager = DialogManager::new();

        manager.show(ConfirmationDialog::quit());
        manager.show(ConfirmationDialog::reset_progress());

        assert_eq!(manager.pending_count(), 2);

        if let Some(dialog) = manager.current_dialog() {
            dialog.confirm();
        }

        assert_eq!(manager.pending_count(), 1);
    }

    #[test]
    fn test_delete_file_dialog() {
        let dialog = ConfirmationDialog::delete_file("test.txt");
        assert!(dialog.message.contains("test.txt"));
    }
}
