# Itération 0016: Refonte du Dashboard (Main Menu)

## 📋 Objectifs

Améliorer l'écran principal pour correspondre au mockup du SPECS.md (section 4.1) :
- Remplacer la liste simple par une grille 2x2 avec 4 cartes fonctionnelles
- Ajouter une barre de progression globale
- Afficher les indicateurs de progression par catégorie
- Ajouter les raccourcis clavier visuels
- Créer un footer informatif avec les commandes disponibles

## 🎯 Livrable

Un dashboard professionnel et intuitif :
- Grille 2x2 avec QWERTY Training, Vim Introduction, Combined Training, Free Practice
- Barre de progression globale avec pourcentage
- Indicateurs "Level X/10" et barres de progression par carte
- Raccourcis `[1]`, `[2]`, etc. pour sélection rapide
- Footer avec toutes les commandes disponibles

## ✅ Tâches Techniques

### 1. Structure du Dashboard

Modifier `app.rs` pour créer un nouveau mode `Dashboard` distinct de `LessonSelection` :

```rust
pub enum AppMode {
    Dashboard(Dashboard),           // Nouveau - écran d'accueil
    LessonSelection(LessonSelection), // Sélection de leçon spécifique
    Qwerty(QwertyMode),
    Vim(VimLessonMode),
    // ...
}
```

### 2. Module Dashboard

Créer `src/modes/dashboard.rs` :

```rust
pub struct Dashboard {
    selected_card: DashboardCard,
    qwerty_progress: ProgressInfo,
    vim_progress: ProgressInfo,
    global_progress: f32,
}

pub enum DashboardCard {
    QwertyTraining,
    VimIntroduction,
    CombinedTraining,
    FreePractice,
}

pub struct ProgressInfo {
    pub current_level: u32,
    pub total_levels: u32,
    pub progress_percent: f32,
    pub last_accessed: Option<DateTime<Utc>>,
}
```

### 3. Rendu du Layout 2x2

Implémenter la grille dans `render_dashboard()` :

```rust
fn render_dashboard(frame: &mut Frame, dashboard: &Dashboard, theme: &ThemeColors) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header avec titre
            Constraint::Length(3),  // Barre de progression globale
            Constraint::Min(10),    // Grille 2x2
            Constraint::Length(3),  // Footer
        ])
        .split(frame.size());

    // Header
    render_header(frame, main_layout[0], theme);

    // Barre de progression globale
    render_global_progress(frame, main_layout[1], dashboard.global_progress, theme);

    // Grille 2x2
    let grid_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_layout[2]);

    let top_row = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(grid_layout[0]);

    let bottom_row = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(grid_layout[1]);

    // Cartes
    render_qwerty_card(frame, top_row[0], &dashboard.qwerty_progress, 
                       dashboard.selected_card == DashboardCard::QwertyTraining, theme);
    render_vim_card(frame, top_row[1], &dashboard.vim_progress,
                    dashboard.selected_card == DashboardCard::VimIntroduction, theme);
    render_combined_card(frame, bottom_row[0],
                         dashboard.selected_card == DashboardCard::CombinedTraining, theme);
    render_sandbox_card(frame, bottom_row[1],
                        dashboard.selected_card == DashboardCard::FreePractice, theme);

    // Footer
    render_footer(frame, main_layout[3], theme);
}
```

### 4. Widgets de Cartes

#### Carte QWERTY Training

```rust
fn render_qwerty_card(frame: &mut Frame, area: Rect, progress: &ProgressInfo, 
                      is_selected: bool, theme: &ThemeColors) {
    let block = Block::default()
        .title("[1] QWERTY Training")
        .borders(Borders::ALL)
        .border_style(if is_selected {
            Style::default().fg(theme.accent)
        } else {
            Style::default().fg(theme.muted)
        });

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Home Row", Style::default().fg(theme.foreground)),
        ]),
        Line::from(vec![
            Span::styled("Symbols & Numbers", Style::default().fg(theme.foreground)),
        ]),
        Line::from(vec![
            Span::styled("Code & Practice", Style::default().fg(theme.foreground)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(format!("Current: Level {}/{}", 
                progress.current_level, progress.total_levels),
                Style::default().fg(theme.highlight)),
        ]),
        Line::from(render_progress_bar(progress.progress_percent, 20, theme)),
        Line::from(""),
        Line::from(vec![
            Span::styled("[Enter] Continue", Style::default().fg(theme.success)),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, inner);
}
```

#### Carte Vim Introduction

```rust
fn render_vim_card(frame: &mut Frame, area: Rect, progress: &ProgressInfo,
                   is_selected: bool, theme: &ThemeColors) {
    let block = Block::default()
        .title("[2] Vim Introduction")
        .borders(Borders::ALL)
        .border_style(if is_selected {
            Style::default().fg(theme.accent)
        } else {
            Style::default().fg(theme.muted)
        });

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("[4] hjkl Navigation", Style::default().fg(theme.foreground)),
        ]),
        Line::from(vec![
            Span::styled("[5] Word Motions (w, b, e)", Style::default().fg(theme.foreground)),
        ]),
        Line::from(vec![
            Span::styled("[6] Text Objects", Style::default().fg(theme.foreground)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(format!("Current: Lesson {}/{}",
                progress.current_level, progress.total_levels),
                Style::default().fg(theme.highlight)),
        ]),
        Line::from(render_progress_bar(progress.progress_percent, 20, theme)),
        Line::from(""),
        Line::from(vec![
            Span::styled("[Enter] Start", Style::default().fg(theme.success)),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, inner);
}
```

#### Cartes Combined Training et Free Practice

```rust
fn render_combined_card(frame: &mut Frame, area: Rect, is_selected: bool, theme: &ThemeColors) {
    let block = Block::default()
        .title("[3] Combined Training")
        .borders(Borders::ALL)
        .border_style(if is_selected {
            Style::default().fg(theme.accent)
        } else {
            Style::default().fg(theme.muted)
        });

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Mix QWERTY + Vim", Style::default().fg(theme.foreground)),
        ]),
        Line::from(vec![
            Span::styled("challenges", Style::default().fg(theme.foreground)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Practice typing while using", Style::default().fg(theme.muted)),
        ]),
        Line::from(vec![
            Span::styled("Vim commands efficiently", Style::default().fg(theme.muted)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("[c] Start Challenge", Style::default().fg(theme.success)),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, inner);
}

fn render_sandbox_card(frame: &mut Frame, area: Rect, is_selected: bool, theme: &ThemeColors) {
    let block = Block::default()
        .title("[4] Free Practice")
        .borders(Borders::ALL)
        .border_style(if is_selected {
            Style::default().fg(theme.accent)
        } else {
            Style::default().fg(theme.muted)
        });

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Open sandbox mode", Style::default().fg(theme.foreground)),
        ]),
        Line::from(vec![
            Span::styled("Import your own files", Style::default().fg(theme.foreground)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Practice with real code", Style::default().fg(theme.muted)),
        ]),
        Line::from(vec![
            Span::styled("using Vim bindings", Style::default().fg(theme.muted)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("[f] Open Editor", Style::default().fg(theme.success)),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, inner);
}
```

### 5. Barre de Progression Globale

```rust
fn render_global_progress(frame: &mut Frame, area: Rect, percent: f32, theme: &ThemeColors) {
    let block = Block::default()
        .borders(Borders::NONE);

    let filled = (percent / 100.0 * 40.0) as usize;
    let bar = format!(
        "Global Progress: [{}{}] {:.0}%",
        "█".repeat(filled),
        "░".repeat(40 - filled),
        percent
    );

    let paragraph = Paragraph::new(bar)
        .block(block)
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme.highlight));

    frame.render_widget(paragraph, area);
}
```

### 6. Helper pour Barre de Progression

```rust
fn render_progress_bar(percent: f32, width: usize, theme: &ThemeColors) -> Line {
    let filled = (percent / 100.0 * width as f32) as usize;
    let bar = format!(
        "[{}{}]",
        "█".repeat(filled),
        "░".repeat(width - filled)
    );

    Line::from(vec![
        Span::styled(bar, Style::default().fg(theme.success)),
    ])
}
```

### 7. Footer

```rust
fn render_footer(frame: &mut Frame, area: Rect, theme: &ThemeColors) {
    let text = vec![
        Line::from(vec![
            Span::styled("[s] Statistics", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[C] Configuration", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[a] About", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[?] Help", Style::default().fg(theme.foreground)),
            Span::raw("  "),
            Span::styled("[q] Quit", Style::default().fg(theme.error)),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center);

    frame.render_widget(paragraph, area);
}
```

### 8. Gestion des Inputs

Modifier la gestion des touches pour le dashboard :

```rust
AppMode::Dashboard(dashboard) => {
    match key.code {
        KeyCode::Char('q') => self.should_quit = true,
        KeyCode::Char('1') | KeyCode::Char('q') if dashboard.selected_card == DashboardCard::QwertyTraining => {
            // Aller à la sélection de leçons QWERTY
            let qwerty_lessons = self.lesson_manager.get_qwerty_lessons();
            self.current_mode = AppMode::LessonSelection(LessonSelection::new(qwerty_lessons));
        }
        KeyCode::Char('2') | KeyCode::Char('v') if dashboard.selected_card == DashboardCard::VimIntroduction => {
            // Aller à la sélection de leçons Vim
            let vim_lessons = self.lesson_manager.get_vim_lessons();
            self.current_mode = AppMode::LessonSelection(LessonSelection::new(vim_lessons));
        }
        KeyCode::Char('3') | KeyCode::Char('c') if dashboard.selected_card == DashboardCard::CombinedTraining => {
            // Ouvrir mode combiné
            // TODO: Implémenter CombinedMode
        }
        KeyCode::Char('4') | KeyCode::Char('f') if dashboard.selected_card == DashboardCard::FreePractice => {
            // Ouvrir sandbox
            if let Ok(sandbox) = SandboxMode::new() {
                self.current_mode = AppMode::Sandbox(sandbox);
            }
        }
        KeyCode::Up => dashboard.move_up(),
        KeyCode::Down => dashboard.move_down(),
        KeyCode::Left => dashboard.move_left(),
        KeyCode::Right => dashboard.move_right(),
        KeyCode::Enter => dashboard.activate_selected(self),
        KeyCode::Char('s') => {
            self.current_mode = AppMode::Stats(StatsView::new(&self.stats_manager));
        }
        KeyCode::Char('C') => {
            self.current_mode = AppMode::Config(ConfigScreen::new(self.config_manager.clone()));
        }
        KeyCode::Char('a') => {
            // Afficher popup About
        }
        KeyCode::Char('?') => {
            // Afficher aide
        }
        _ => {}
    }
}
```

### 9. Navigation dans la Grille

Implémenter les méthodes de navigation :

```rust
impl Dashboard {
    pub fn move_up(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::QwertyTraining,
            DashboardCard::VimIntroduction => DashboardCard::VimIntroduction,
            DashboardCard::CombinedTraining => DashboardCard::QwertyTraining,
            DashboardCard::FreePractice => DashboardCard::VimIntroduction,
        };
    }

    pub fn move_down(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::CombinedTraining,
            DashboardCard::VimIntroduction => DashboardCard::FreePractice,
            DashboardCard::CombinedTraining => DashboardCard::CombinedTraining,
            DashboardCard::FreePractice => DashboardCard::FreePractice,
        };
    }

    pub fn move_left(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::QwertyTraining,
            DashboardCard::VimIntroduction => DashboardCard::QwertyTraining,
            DashboardCard::CombinedTraining => DashboardCard::CombinedTraining,
            DashboardCard::FreePractice => DashboardCard::CombinedTraining,
        };
    }

    pub fn move_right(&mut self) {
        self.selected_card = match self.selected_card {
            DashboardCard::QwertyTraining => DashboardCard::VimIntroduction,
            DashboardCard::VimIntroduction => DashboardCard::VimIntroduction,
            DashboardCard::CombinedTraining => DashboardCard::FreePractice,
            DashboardCard::FreePractice => DashboardCard::FreePractice,
        };
    }
}
```

### 10. Calcul des Progrès

Intégrer avec StatsManager pour obtenir les vraies données :

```rust
impl Dashboard {
    pub fn new(stats_manager: &StatsManager, lesson_manager: &LessonManager) -> Self {
        let qwerty_progress = Self::calculate_qwerty_progress(stats_manager, lesson_manager);
        let vim_progress = Self::calculate_vim_progress(stats_manager, lesson_manager);
        let global_progress = (qwerty_progress.progress_percent + vim_progress.progress_percent) / 2.0;

        Self {
            selected_card: DashboardCard::QwertyTraining,
            qwerty_progress,
            vim_progress,
            global_progress,
        }
    }

    fn calculate_qwerty_progress(stats: &StatsManager, lessons: &LessonManager) -> ProgressInfo {
        let qwerty_lessons = lessons.get_qwerty_lessons();
        let total = qwerty_lessons.len() as u32;
        
        // Compter les leçons complétées basé sur les stats
        let completed = stats.get_completed_qwerty_levels();
        let percent = if total > 0 {
            (completed as f32 / total as f32) * 100.0
        } else {
            0.0
        };

        ProgressInfo {
            current_level: completed + 1,
            total_levels: total,
            progress_percent: percent,
            last_accessed: stats.get_last_qwerty_session(),
        }
    }

    fn calculate_vim_progress(stats: &StatsManager, lessons: &LessonManager) -> ProgressInfo {
        let vim_lessons = lessons.get_vim_lessons();
        let total = vim_lessons.len() as u32;
        
        let completed = stats.get_completed_vim_levels();
        let percent = if total > 0 {
            (completed as f32 / total as f32) * 100.0
        } else {
            0.0
        };

        ProgressInfo {
            current_level: completed + 1,
            total_levels: total,
            progress_percent: percent,
            last_accessed: stats.get_last_vim_session(),
        }
    }
}
```

### 11. Méthodes à Ajouter dans StatsManager

```rust
impl StatsManager {
    pub fn get_completed_qwerty_levels(&self) -> u32 {
        // Compter le nombre de niveaux QWERTY complétés
        self.user_progress.sessions
            .iter()
            .filter(|s| s.is_qwerty_lesson())
            .map(|s| s.lesson_level())
            .max()
            .unwrap_or(0)
    }

    pub fn get_completed_vim_levels(&self) -> u32 {
        // Compter le nombre de niveaux Vim complétés
        self.user_progress.sessions
            .iter()
            .filter(|s| s.is_vim_lesson())
            .map(|s| s.lesson_level())
            .max()
            .unwrap_or(0)
    }

    pub fn get_last_qwerty_session(&self) -> Option<DateTime<Utc>> {
        self.user_progress.sessions
            .iter()
            .filter(|s| s.is_qwerty_lesson())
            .map(|s| s.date)
            .max()
    }

    pub fn get_last_vim_session(&self) -> Option<DateTime<Utc>> {
        self.user_progress.sessions
            .iter()
            .filter(|s| s.is_vim_lesson())
            .map(|s| s.date)
            .max()
    }
}
```

### 12. Module Modes

Ajouter le nouveau module dans `src/modes/mod.rs` :

```rust
pub mod dashboard;
pub use dashboard::{Dashboard, DashboardCard};
```

## 🎓 Critères d'Acceptation

- [x] Dashboard affiche une grille 2x2 avec 4 cartes distinctes
- [x] Barre de progression globale visible en haut avec pourcentage
- [x] Chaque carte affiche son titre avec raccourci clavier `[1]`, `[2]`, etc.
- [x] Cartes QWERTY et Vim montrent "Level X/10" ou "Lesson X/20"
- [x] Barres de progression visuelles `[████░░░░░░]` dans chaque carte
- [x] Navigation avec flèches fonctionne dans la grille 2x2
- [x] Raccourcis `1`, `2`, `3`, `4` sélectionnent directement les cartes
- [x] Footer affiche `[s] Statistics [C] Configuration [a] About [?] Help [q] Quit`
- [x] Bordure de la carte sélectionnée en couleur accentuée
- [x] App démarre sur le Dashboard (pas sur LessonSelection)
- [x] `Enter` sur une carte ouvre la sélection de leçons appropriée
- [x] Progression calculée à partir des stats réelles de l'utilisateur
- [x] Pas de régression sur les fonctionnalités existantes

## 📝 Notes

**Temps estimé:** 6-8 heures

**Fichiers à modifier:**
- `src/app.rs` - Ajouter le mode Dashboard, modifier le rendu
- `src/modes/mod.rs` - Exporter le nouveau module
- `src/modes/dashboard.rs` - Nouveau fichier (créer)
- `src/stats_manager.rs` - Ajouter méthodes de récupération de progression

**Points d'attention:**
- Garder la compatibilité avec le mode LessonSelection existant
- S'assurer que la navigation clavier est intuitive
- Tester avec différentes tailles de terminal
- Les méthodes de stats peuvent retourner des valeurs par défaut si pas encore implémentées

**Mockup de référence:** SPECS.md section 4.1 "Dashboard (Main Menu)"

**Design cible:**
```
┌───────────────────────────────────────────────────────────────┐
│ Header: AZERTY→QWERTY + Vim Trainer    [?] Help  [q] Quit    │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  Global Progress: [████████████████░░░░░░] 72%               │
│                                                               │
│  ┌────────────────────────┐  ┌──────────────────────────────┐│
│  │ [1] QWERTY Training    │  │ [2] Vim Introduction         ││
│  │                        │  │                              ││
│  │ Home Row               │  │ [4] hjkl Navigation          ││
│  │ Symbols & Numbers      │  │ [5] Word Motions (w, b, e)   ││
│  │ Code & Practice        │  │ [6] Text Objects             ││
│  │                        │  │                              ││
│  │ Current: Level 3/10    │  │ Current: Lesson 2/20         ││
│  │ Progress: [████░░░░░░] │  │ Progress: [██░░░░░░░░]       ││
│  │                        │  │                              ││
│  │ [Enter] Continue       │  │ [Enter] Start                ││
│  └────────────────────────┘  └──────────────────────────────┘│
│                                                               │
│  ┌────────────────────────┐  ┌──────────────────────────────┐│
│  │ [3] Combined Training  │  │ [4] Free Practice            ││
│  │                        │  │                              ││
│  │ Mix QWERTY + Vim       │  │ Open sandbox mode            ││
│  │ challenges             │  │ Import your own files        ││
│  │                        │  │                              ││
│  │ [c] Start Challenge    │  │ [f] Open Editor              ││
│  └────────────────────────┘  └──────────────────────────────┘│
│                                                               │
│  [s] Statistics  [C] Configuration  [a] About                │
└───────────────────────────────────────────────────────────────┘
```
