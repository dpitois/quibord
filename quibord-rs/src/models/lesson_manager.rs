use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::models::lesson::Lesson;

pub struct LessonManager {
    lessons: HashMap<String, Lesson>,
    lessons_by_level: Vec<(u32, Vec<String>)>,
}

#[allow(dead_code)]
impl LessonManager {
    pub fn new() -> Self {
        Self {
            lessons: HashMap::new(),
            lessons_by_level: Vec::new(),
        }
    }

    pub fn load_from_directory(&mut self, path: &str) -> Result<()> {
        let lesson_dirs = ["qwerty", "vim", "combined"];

        for dir in &lesson_dirs {
            let full_path = Path::new(path).join(dir);
            if !full_path.exists() {
                continue;
            }

            self.load_recursive(&full_path)?;
        }

        self.organize_by_level();
        Ok(())
    }

    fn load_recursive(&mut self, path: &Path) -> Result<()> {
        if path.is_dir() {
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                self.load_recursive(&entry.path())?;
            }
        } else if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            self.load_lesson_file(path)?;
        }
        Ok(())
    }

    fn load_lesson_file(&mut self, path: &Path) -> Result<()> {
        let content =
            fs::read_to_string(path).with_context(|| format!("Failed to read {:?}", path))?;

        let lesson: Lesson =
            toml::from_str(&content).with_context(|| format!("Failed to parse {:?}", path))?;

        self.lessons.insert(lesson.id.clone(), lesson);
        Ok(())
    }

    fn organize_by_level(&mut self) {
        let mut levels: HashMap<u32, Vec<String>> = HashMap::new();

        for (id, lesson) in &self.lessons {
            levels.entry(lesson.level).or_default().push(id.clone());
        }

        let mut sorted_levels: Vec<_> = levels.into_iter().collect();
        sorted_levels.sort_by_key(|(level, _)| *level);

        self.lessons_by_level = sorted_levels;
    }

    pub fn get_lesson(&self, id: &str) -> Option<&Lesson> {
        self.lessons.get(id)
    }

    pub fn get_lessons_by_level(&self, level: u32) -> Vec<&Lesson> {
        self.lessons_by_level
            .iter()
            .find(|(l, _)| *l == level)
            .map(|(_, ids)| ids.iter().filter_map(|id| self.lessons.get(id)).collect())
            .unwrap_or_default()
    }

    pub fn get_all_lessons(&self) -> Vec<&Lesson> {
        // Return lessons sorted by level
        let mut lessons: Vec<&Lesson> = self.lessons.values().collect();
        lessons.sort_by_key(|l| l.level);
        lessons
    }

    pub fn get_qwerty_lessons(&self) -> Vec<Lesson> {
        let mut lessons: Vec<Lesson> = self
            .lessons
            .values()
            .filter(|l| {
                matches!(
                    l.category,
                    crate::models::lesson::LessonCategory::QwertyLetters
                        | crate::models::lesson::LessonCategory::QwertySymbols
                        | crate::models::lesson::LessonCategory::QwertyProblematic
                        | crate::models::lesson::LessonCategory::QwertyWords
                        | crate::models::lesson::LessonCategory::QwertyCode
                )
            })
            .cloned()
            .collect();
        lessons.sort_by_key(|l| l.level);
        lessons
    }

    pub fn get_vim_lessons(&self) -> Vec<Lesson> {
        let mut lessons: Vec<Lesson> = self
            .lessons
            .values()
            .filter(|l| {
                matches!(
                    l.category,
                    crate::models::lesson::LessonCategory::VimNavigation
                        | crate::models::lesson::LessonCategory::VimEditing
                        | crate::models::lesson::LessonCategory::VimTextObjects
                        | crate::models::lesson::LessonCategory::VimAdvanced
                )
            })
            .cloned()
            .collect();
        lessons.sort_by_key(|l| l.level);
        lessons
    }

    pub fn get_combined_lessons(&self) -> Vec<Lesson> {
        let mut lessons: Vec<Lesson> = self
            .lessons
            .values()
            .filter(|l| matches!(l.category, crate::models::lesson::LessonCategory::Combined))
            .cloned()
            .collect();
        lessons.sort_by_key(|l| l.level);
        lessons
    }
}
