# Itération 0012: Mode Sandbox et Pratique Libre

## 📋 Objectifs

Créer un mode sandbox où l'utilisateur peut :
- S'entraîner librement avec du texte personnalisé
- Importer ses propres fichiers
- Voir ses statistiques en temps réel
- Pratiquer sans contraintes de leçon

## 🎯 Livrable

Un mode sandbox complet avec :
- Éditeur de texte fonctionnel
- Import de fichiers texte
- Stats en temps réel (WPM, commandes Vim)
- Sauvegarde des fichiers
- Historique des sessions

## ✅ Tâches Techniques

### 1. Créer le mode sandbox
```rust
pub struct SandboxMode {
    vim_editor: VimEditor,
    filename: Option<String>,
    is_modified: bool,
    wpm_tracker: WpmTracker,
    vim_stats: VimCommandStats,
}

pub struct VimCommandStats {
    pub commands_used: HashMap<String, u32>,
    pub mode_switches: u32,
    pub time_in_normal: Duration,
    pub time_in_insert: Duration,
}
```

### 2. Implémenter l'import de fichiers
```rust
impl SandboxMode {
    pub fn open_file(&mut self, path: &str) -> Result<()> {
        let content = fs::read_to_string(path)?;
        self.vim_editor.load_content(content);
        self.filename = Some(path.to_string());
        Ok(())
    }
    
    pub fn save_file(&self) -> Result<()> {
        if let Some(filename) = &self.filename {
            let content = self.vim_editor.get_content().join("\n");
            fs::write(filename, content)?;
        }
        Ok(())
    }
}
```

### 3. Stats en temps réel
```rust
pub fn render_sandbox(&self, frame: &mut Frame, area: Rect) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(10),     // Éditeur
            Constraint::Length(5),   // Stats bar
        ])
        .split(area);
    
    // Rendre l'éditeur
    self.vim_editor.render(frame, layout[0]);
    
    // Rendre la barre de stats
    let stats_text = format!(
        "WPM: {} | Mode: {:?} | Commands: {} | File: {}",
        self.wpm_tracker.current_wpm(),
        self.vim_editor.mode(),
        self.vim_stats.total_commands(),
        self.filename.as_deref().unwrap_or("untitled")
    );
    
    let stats = Paragraph::new(stats_text)
        .block(Block::default().borders(Borders::TOP));
    frame.render_widget(stats, layout[1]);
}
```

### 4. Dialogue d'ouverture de fichier
```rust
pub struct FileDialog {
    current_dir: PathBuf,
    selected: usize,
    files: Vec<PathBuf>,
}

impl FileDialog {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("Open File")
            .borders(Borders::ALL);
        
        let items: Vec<ListItem> = self.files
            .iter()
            .enumerate()
            .map(|(i, path)| {
                let style = if i == self.selected {
                    Style::default().bg(Color::Blue)
                } else {
                    Style::default()
                };
                ListItem::new(path.to_string_lossy().to_string()).style(style)
            })
            .collect();
        
        let list = List::new(items).block(block);
        frame.render_widget(list, area);
    }
}
```

## 🎓 Critères d'Acceptation

- [x] Mode sandbox accessible depuis le menu (touche 'b')
- [x] Éditeur Vim complet fonctionnel
- [x] :e filename ouvre un fichier
- [x] :w sauvegarde le fichier
- [x] Stats WPM en temps réel
- [x] Compteur de commandes Vim
- [x] Navigation dans l'arborescence
- [x] Affichage du nom de fichier modifié

## 📝 Notes

**Temps estimé:** 4-5 heures

**Conseils:**
- Limiter les fichiers à ouvrir (< 1000 lignes pour l'instant)
- Ajouter une confirmation avant de quitter si modifié
- Permettre de créer de nouveaux fichiers

**Prochaine étape:** Système de configuration.
