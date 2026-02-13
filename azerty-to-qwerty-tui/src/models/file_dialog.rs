use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct FileDialog {
    current_dir: PathBuf,
    selected: usize,
    files: Vec<PathBuf>,
    error_message: Option<String>,
}

#[allow(dead_code)]
impl FileDialog {
    pub fn new() -> anyhow::Result<Self> {
        let current_dir = std::env::current_dir()?;
        let mut dialog = Self {
            current_dir,
            selected: 0,
            files: Vec::new(),
            error_message: None,
        };
        dialog.refresh_files()?;
        Ok(dialog)
    }

    pub fn with_path(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let current_dir = path.as_ref().to_path_buf();
        let mut dialog = Self {
            current_dir,
            selected: 0,
            files: Vec::new(),
            error_message: None,
        };
        dialog.refresh_files()?;
        Ok(dialog)
    }

    pub fn refresh_files(&mut self) -> anyhow::Result<()> {
        self.files.clear();

        // Add parent directory entry
        if let Some(parent) = self.current_dir.parent() {
            self.files.push(parent.to_path_buf());
        }

        // Read directory contents
        match fs::read_dir(&self.current_dir) {
            Ok(entries) => {
                let mut dirs = Vec::new();
                let mut files = Vec::new();

                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        dirs.push(path);
                    } else if path.is_file() {
                        // Only include text files
                        if Self::is_text_file(&path) {
                            files.push(path);
                        }
                    }
                }

                // Sort: directories first, then files
                dirs.sort();
                files.sort();

                self.files.extend(dirs);
                self.files.extend(files);
                self.error_message = None;
            }
            Err(e) => {
                self.error_message = Some(format!("Error reading directory: {}", e));
            }
        }

        // Reset selection
        self.selected = 0;
        Ok(())
    }

    fn is_text_file(path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_lowercase();
            matches!(
                ext.as_str(),
                "txt"
                    | "rs"
                    | "toml"
                    | "md"
                    | "json"
                    | "yaml"
                    | "yml"
                    | "py"
                    | "js"
                    | "ts"
                    | "html"
                    | "css"
                    | "c"
                    | "cpp"
                    | "h"
                    | "hpp"
                    | "go"
                    | "java"
                    | "rb"
                    | "sh"
                    | "bash"
                    | "zsh"
                    | "fish"
                    | "vim"
                    | "lua"
            )
        } else {
            // Files without extension might be text files (like Makefile, README, etc.)
            true
        }
    }

    pub fn next(&mut self) {
        if !self.files.is_empty() {
            self.selected = (self.selected + 1) % self.files.len();
        }
    }

    pub fn previous(&mut self) {
        if !self.files.is_empty() {
            self.selected = if self.selected == 0 {
                self.files.len() - 1
            } else {
                self.selected - 1
            };
        }
    }

    pub fn select_current(&mut self) -> Option<PathBuf> {
        if let Some(path) = self.files.get(self.selected) {
            if path.is_dir() {
                // Navigate into directory
                self.current_dir = path.clone();
                let _ = self.refresh_files();
                None
            } else {
                // Return file path
                Some(path.clone())
            }
        } else {
            None
        }
    }

    pub fn get_current_path(&self) -> Option<&PathBuf> {
        self.files.get(self.selected)
    }

    pub fn get_files(&self) -> &[PathBuf] {
        &self.files
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn current_dir(&self) -> &Path {
        &self.current_dir
    }

    pub fn error_message(&self) -> Option<&str> {
        self.error_message.as_deref()
    }

    pub fn is_directory_selected(&self) -> bool {
        self.get_current_path().map(|p| p.is_dir()).unwrap_or(false)
    }

    pub fn go_up(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            self.current_dir = parent.to_path_buf();
            let _ = self.refresh_files();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_dialog_new() {
        let dialog = FileDialog::new();
        assert!(dialog.is_ok());
    }

    #[test]
    fn test_is_text_file() {
        assert!(FileDialog::is_text_file(Path::new("test.rs")));
        assert!(FileDialog::is_text_file(Path::new("test.txt")));
        assert!(FileDialog::is_text_file(Path::new("test.md")));
        assert!(!FileDialog::is_text_file(Path::new("test.exe")));
        assert!(!FileDialog::is_text_file(Path::new("test.bin")));
    }
}
