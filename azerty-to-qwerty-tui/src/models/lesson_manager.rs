use std::collections::HashMap;
use std::fs;
use std::path::Path;
use anyhow::{Context, Result};

use crate::models::lesson::Lesson;

pub struct LessonManager {
    lessons: HashMap<String, Lesson>,
    lessons_by_level: Vec<(u32, Vec<String>)>,
}

impl LessonManager {
    pub fn new() -> Self {
        Self {
            lessons: HashMap::new(),
            lessons_by_level: Vec::new(),
        }
    }
    
    pub fn load_from_directory(&mut self, path: &str) -> Result<()> {
        let lesson_dirs = ["qwerty", "vim"];
        
        for dir in &lesson_dirs {
            let full_path = Path::new(path).join(dir);
            if !full_path.exists() {
                continue;
            }
            
            for entry in fs::read_dir(&full_path)? {
                let entry = entry?;
                let path = entry.path();
                
                if path.extension().and_then(|s| s.to_str()) == Some("toml") {
                    self.load_lesson_file(&path)?;
                }
            }
        }
        
        self.organize_by_level();
        Ok(())
    }
    
    fn load_lesson_file(&mut self, path: &Path) -> Result<()> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read {:?}", path))?;
        
        let lesson: Lesson = toml::from_str(&content)
            .with_context(|| format!("Failed to parse {:?}", path))?;
        
        self.lessons.insert(lesson.id.clone(), lesson);
        Ok(())
    }
    
    fn organize_by_level(&mut self) {
        let mut levels: HashMap<u32, Vec<String>> = HashMap::new();
        
        for (id, lesson) in &self.lessons {
            levels.entry(lesson.level)
                .or_default()
                .push(id.clone());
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
            .map(|(_, ids)| {
                ids.iter()
                    .filter_map(|id| self.lessons.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }
    
    pub fn get_all_lessons(&self) -> Vec<&Lesson> {
        self.lessons.values().collect()
    }
}
