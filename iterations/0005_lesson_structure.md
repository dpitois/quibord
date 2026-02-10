# Itération 0005: Structure des Leçons et Chargement

## 📋 Objectifs

Créer le système de gestion des leçons :
- Structure de données pour les leçons et exercices
- Chargement depuis des fichiers TOML
- Organisation en niveaux progressifs
- Validation des données

## 🎯 Livrable

Un système de leçons qui :
- Charge des leçons depuis des fichiers TOML
- Organise les leçons par niveaux (1-30)
- Valide la structure des données
- Affiche une liste de leçons disponibles
- Permet de sélectionner une leçon

## ✅ Tâches Techniques

### 1. Définir les structures de données
```rust
// src/models/lesson.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Lesson {
    pub id: String,
    pub level: u32,
    pub category: LessonCategory,
    pub title: String,
    pub description: String,
    pub exercises: Vec<Exercise>,
    pub target_wpm: u32,
    pub target_accuracy: f32,
    #[serde(default)]
    pub focus_keys: Vec<char>,
    #[serde(default)]
    pub hints: Vec<String>,
    pub estimated_duration_minutes: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LessonCategory {
    QwertyLetters,
    QwertySymbols,
    QwertyProblematic,
    QwertyWords,
    QwertyCode,
    VimNavigation,
    VimEditing,
    VimTextObjects,
    VimAdvanced,
    Combined,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Exercise {
    pub id: String,
    pub content: String,
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default)]
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    #[default]
    TypeToCopy,
    VimNavigation,
    VimCommand,
}
```

### 2. Créer le gestionnaire de leçons
```rust
// src/models/lesson_manager.rs
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use anyhow::{Context, Result};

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
```

### 3. Créer les fichiers de leçons exemples
```toml
# data/lessons/qwerty/level_01.toml
id = "qwerty_level_01"
level = 1
category = "QwertyLetters"
title = "Home Row: ASDF JKL;"
description = "Master the home row keys where your fingers rest"
target_wpm = 30
target_accuracy = 95.0
focus_keys = ['a', 's', 'd', 'f', 'j', 'k', 'l', ';']
hints = [
    "Place your left fingers on ASDF",
    "Place your right fingers on JKL;",
    "Feel the bumps on F and J keys"
]
estimated_duration_minutes = 5

[[exercises]]
id = "home_row_1"
content = "asdf asdf asdf jkl; jkl; asdf jkl;"
display_mode = "TypeToCopy"

[[exercises]]
id = "home_row_2"
content = "sad fad lad dad; ask flask fall;"
display_mode = "TypeToCopy"

[[exercises]]
id = "home_row_3"
content = "a j; s k; d l; f f; j a; k s; l d; ; f"
display_mode = "TypeToCopy"
```

```toml
# data/lessons/qwerty/level_05.toml
id = "qwerty_level_05"
level = 5
category = "QwertyProblematic"
title = "AZERTY Problematic Keys"
description = "Practice keys that change position between AZERTY and QWERTY"
target_wpm = 40
target_accuracy = 90.0
focus_keys = ['a', 'q', 'z', 'w', 'm', ';']
hints = [
    "A is now to the LEFT of Q",
    "Z and W are swapped",
    "M moved to the bottom row, semicolon took its place"
]
estimated_duration_minutes = 10

[[exercises]]
id = "prob_aq_1"
content = "aqua quality zap wizard amaze queen query"
display_mode = "TypeToCopy"
hint = "Watch out for A and Q positions!"

[[exercises]]
id = "prob_zw_1"
content = "zoom wave zone wasp wizard zombie zealous"
display_mode = "TypeToCopy"
hint = "Z and W are swapped compared to AZERTY"

[[exercises]]
id = "prob_m_1"
content = "machine; machine; maison; maison; moment; moment;"
display_mode = "TypeToCopy"
hint = "M is now near the comma"
```

### 4. Créer l'écran de sélection des leçons
```rust
// src/modes/lesson_selection.rs
use ratatui::{
    widgets::{Block, Borders, List, ListItem, Paragraph},
    style::{Color, Style},
    text::Text,
};

pub struct LessonSelection {
    lessons: Vec<&'static Lesson>,
    selected: usize,
}

impl LessonSelection {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("Select a Lesson")
            .borders(Borders::ALL);
        
        let items: Vec<ListItem> = self.lessons
            .iter()
            .enumerate()
            .map(|(i, lesson)| {
                let style = if i == self.selected {
                    Style::default().bg(Color::Blue).fg(Color::White)
                } else {
                    Style::default()
                };
                
                ListItem::new(format!("{:2}. {} - {}", 
                    lesson.level, 
                    lesson.title,
                    lesson.description
                )).style(style)
            })
            .collect();
        
        let list = List::new(items).block(block);
        frame.render_widget(list, area);
    }
    
    pub fn next(&mut self) {
        self.selected = (self.selected + 1) % self.lessons.len();
    }
    
    pub fn previous(&mut self) {
        if self.selected == 0 {
            self.selected = self.lessons.len() - 1;
        } else {
            self.selected -= 1;
        }
    }
    
    pub fn selected_lesson(&self) -> Option<&Lesson> {
        self.lessons.get(self.selected).copied()
    }
}
```

### 5. Intégrer dans l'application
```rust
// Dans app.rs
pub struct App {
    lesson_manager: LessonManager,
    current_mode: AppMode,
    // ...
}

pub enum AppMode {
    Dashboard,
    LessonSelection(LessonSelection),
    Lesson(LessonMode),
    // ...
}

impl App {
    pub fn new() -> Result<Self> {
        let mut lesson_manager = LessonManager::new();
        lesson_manager.load_from_directory("data/lessons")?;
        
        Ok(Self {
            lesson_manager,
            current_mode: AppMode::Dashboard,
            // ...
        })
    }
}
```

## 🎓 Critères d'Acceptation

- [x] Les leçons se chargent depuis les fichiers TOML au démarrage
- [x] Structure Lesson/Exercise fonctionnelle
- [x] Écran de sélection affiche les leçons par niveau
- [x] Navigation ↑↓ fonctionne dans la liste
- [x] Enter sélectionne une leçon
- [x] Validation des fichiers TOML (erreurs explicites)
- [x] Au moins 2 leçons de test chargées
- [x] Les métadonnées s'affichent (titre, description, niveau)

**✅ Itération validée le 10/02/2026**

## 📚 Ressources

- [Serde Documentation](https://serde.rs/)
- [TOML Format](https://toml.io/en/)
- [Ratatui List Widget](https://docs.rs/ratatui/latest/ratatui/widgets/struct.List.html)

## 📝 Notes pour le Développeur

**Temps estimé:** 3-4 heures

**Organisation des fichiers:**
```
data/lessons/
├── qwerty/
│   ├── level_01.toml
│   ├── level_02.toml
│   └── ...
└── vim/
    ├── level_11.toml
    └── ...
```

**Bonnes pratiques:**
- Utiliser des IDs uniques pour chaque leçon
- Valider les leçons au chargement (niveaux cohérents, exercices non vides)
- Gérer les erreurs de parsing gracieusement
- Logger les leçons chargées pour debug

**Debugging:**
```rust
// Dans lesson_manager
println!("Loaded {} lessons", self.lessons.len());
for (level, ids) in &self.lessons_by_level {
    println!("Level {}: {} lessons", level, ids.len());
}
```

**Prochaine étape:** Mode QWERTY avec saisie de texte et calcul de statistiques.
