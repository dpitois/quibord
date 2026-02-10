# Itération 0003: Intégration Ratatui et Layout

## 📋 Objectifs

Intégrer le framework Ratatui pour créer des interfaces riches avec gestion des layouts, widgets, et rendu efficace.

## 🎯 Livrable

Une application TUI avec :
- Framework Ratatui intégré et fonctionnel
- Layout responsive avec zones distinctes
- Widgets basiques (Block, Paragraph, Borders)
- Gestion des couleurs et styles
- Interface dashboard simple

## ✅ Tâches Techniques

### 1. Créer app.rs avec Terminal Backend
```rust
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io;

pub struct App {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    should_quit: bool,
}

impl App {
    pub fn new() -> io::Result<Self> {
        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;
        
        Ok(Self {
            terminal,
            should_quit: false,
        })
    }
    
    pub fn run(&mut self) -> io::Result<()> {
        while !self.should_quit {
            self.terminal.draw(|f| {
                ui::render(f);
            })?;
            
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    self.should_quit = true;
                }
            }
        }
        Ok(())
    }
}
```

### 2. Créer ui/layout.rs
```rust
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

pub fn render(frame: &mut Frame) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(10),    // Content
            Constraint::Length(3),  // Footer
        ])
        .split(frame.size());
    
    // Header
    let header = Paragraph::new("AZERTY → QWERTY Trainer")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(header, main_layout[0]);
    
    // Content area avec sous-layout
    let content_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(main_layout[1]);
    
    let left = Paragraph::new("Zone gauche")
        .block(Block::default().title("QWERTY").borders(Borders::ALL));
    let right = Paragraph::new("Zone droite")
        .block(Block::default().title("Vim").borders(Borders::ALL));
    
    frame.render_widget(left, content_layout[0]);
    frame.render_widget(right, content_layout[1]);
    
    // Footer
    let footer = Paragraph::new("Press 'q' to quit | Press '?' for help")
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center);
    frame.render_widget(footer, main_layout[2]);
}
```

### 3. Implémenter ui/mod.rs
```rust
pub mod layout;

pub use layout::render;
```

### 4. Mettre à jour main.rs
```rust
mod app;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    terminal::Terminal::init()?;
    
    let mut app = app::App::new()?;
    let result = app.run();
    
    terminal::Terminal::cleanup()?;
    result?;
    
    Ok(())
}
```

### 5. Ajouter gestion des couleurs (themes.rs)
```rust
use ratatui::style::Color;

pub struct Theme {
    pub background: Color,
    pub foreground: Color,
    pub accent: Color,
    pub success: Color,
    pub error: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: Color::Black,
            foreground: Color::White,
            accent: Color::Cyan,
            success: Color::Green,
            error: Color::Red,
        }
    }
}
```

## 🎓 Critères d'Acceptation

- [x] L'interface s'affiche avec Ratatui
- [x] Layout responsive (3 zones : header, content, footer)
- [x] Content divisé en 2 colonnes égales
- [x] Bordures et titres visibles
- [x] Couleurs appliquées (cyan header, gris footer)
- [x] 'q' quitte proprement
- [x] Redimensionnement met à jour l'affichage
- [x] Pas de flickering

**✅ Itération validée le 10/02/2026**

## 📚 Ressources

- [Ratatui Layout Guide](https://ratatui.rs/concepts/layout/)
- [Ratatui Widgets](https://ratatui.rs/concepts/widgets/)
- [Ratatui Styling](https://ratatui.rs/concepts/styling/)

## 📝 Notes pour le Développeur

**Temps estimé:** 2-3 heures

**Points importants:**
- `frame.size()` donne la taille disponible
- `Layout::split()` divise un Rect en plusieurs
- Toujours utiliser `Constraint` flexible (Min, Percentage)
- Les widgets sont immutables - on les recrée à chaque frame

**Performance:**
- Ratatui optimise le rendu (ne redraw que ce qui change)
- Éviter les allocations dans la boucle de rendu
- Utiliser `Cow<str>` pour les textes dynamiques

**Debugging:**
```rust
// Afficher la taille pour debug
let area = frame.size();
frame.render_widget(
    Paragraph::new(format!("Size: {}x{}", area.width, area.height)),
    area,
);
```

**Prochaine étape:** Créer le widget clavier visuel interactif.
