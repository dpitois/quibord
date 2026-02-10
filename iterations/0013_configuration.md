# Itération 0013: Système de Configuration

## 📋 Objectifs

Implémenter un système de configuration complet :
- Fichier de configuration TOML
- Thèmes de couleur multiples
- Personnalisation des raccourcis
- Persistance des préférences

## 🎯 Livrable

Un système de config qui permet :
- Changer de thème (Dracula, Gruvbox, Nord, etc.)
- Modifier les raccourcis clavier
- Configurer les objectifs (WPM cible, etc.)
- Sauvegarder les préférences utilisateur

## ✅ Tâches Techniques

### 1. Définir la configuration
```rust
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub qwerty: QwertyConfig,
    pub vim: VimConfig,
    pub keybindings: KeyBindings,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeneralConfig {
    pub theme: String,
    pub language: String,
    pub show_keyboard: bool,
    pub sound_enabled: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct QwertyConfig {
    pub target_wpm: u32,
    pub min_accuracy: f32,
    pub show_azerty_overlay: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct KeyBindings {
    pub quit: String,
    pub help: String,
    pub menu: String,
}
```

### 2. Gestionnaire de configuration
```rust
pub struct ConfigManager {
    config: Config,
    config_path: PathBuf,
}

impl ConfigManager {
    pub fn new() -> Result<Self> {
        let proj_dirs = ProjectDirs::from("com", "azerty-trainer", "azerty-trainer")
            .context("Could not determine project directories")?;
        
        let config_dir = proj_dirs.config_dir();
        fs::create_dir_all(config_dir)?;
        
        let config_path = config_dir.join("config.toml");
        
        let config = if config_path.exists() {
            Self::load_config(&config_path)?
        } else {
            let default = Self::default_config();
            Self::save_config(&config_path, &default)?;
            default
        };
        
        Ok(Self {
            config,
            config_path,
        })
    }
    
    pub fn load_config(path: &Path) -> Result<Config> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
    
    pub fn save_config(&self) -> Result<()> {
        let toml = toml::to_string_pretty(&self.config)?;
        fs::write(&self.config_path, toml)?;
        Ok(())
    }
    
    pub fn get_config(&self) -> &Config {
        &self.config
    }
    
    pub fn set_theme(&mut self, theme: &str) {
        self.config.general.theme = theme.to_string();
        let _ = self.save_config();
    }
}
```

### 3. Système de thèmes
```rust
pub enum Theme {
    Dracula,
    Gruvbox,
    Nord,
    SolarizedDark,
    Monokai,
}

impl Theme {
    pub fn colors(&self) -> ThemeColors {
        match self {
            Theme::Dracula => ThemeColors {
                background: Color::Rgb(40, 42, 54),
                foreground: Color::Rgb(248, 248, 242),
                accent: Color::Rgb(139, 233, 253),
                success: Color::Rgb(80, 250, 123),
                error: Color::Rgb(255, 85, 85),
                warning: Color::Rgb(241, 250, 140),
            },
            Theme::Gruvbox => ThemeColors {
                background: Color::Rgb(40, 40, 40),
                foreground: Color::Rgb(235, 219, 178),
                accent: Color::Rgb(131, 165, 152),
                success: Color::Rgb(184, 187, 38),
                error: Color::Rgb(204, 36, 29),
                warning: Color::Rgb(215, 153, 33),
            },
            // ... autres thèmes
        }
    }
}
```

### 4. Écran de configuration
```rust
pub struct ConfigScreen {
    config: Config,
    selected_option: usize,
    options: Vec<ConfigOption>,
}

pub enum ConfigOption {
    ThemeSelect { current: String },
    ToggleKeyboard { enabled: bool },
    TargetWpm { value: u32 },
    // ... etc
}

impl ConfigScreen {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("Configuration")
            .borders(Borders::ALL);
        
        let items: Vec<ListItem> = self.options
            .iter()
            .enumerate()
            .map(|(i, opt)| {
                let text = match opt {
                    ConfigOption::ThemeSelect { current } => {
                        format!("Theme: {}", current)
                    }
                    ConfigOption::ToggleKeyboard { enabled } => {
                        format!("Show Keyboard: {}", if *enabled { "Yes" } else { "No" })
                    }
                    ConfigOption::TargetWpm { value } => {
                        format!("Target WPM: {}", value)
                    }
                };
                
                let style = if i == self.selected_option {
                    Style::default().bg(Color::Blue)
                } else {
                    Style::default()
                };
                
                ListItem::new(text).style(style)
            })
            .collect();
        
        let list = List::new(items).block(block);
        frame.render_widget(list, area);
    }
}
```

### 5. Fichier de config par défaut
```toml
[general]
theme = "dracula"
language = "fr"
show_keyboard = true
sound_enabled = false

[qwerty]
target_wpm = 60
min_accuracy = 95.0
show_azerty_overlay = true

[vim]
show_cheatsheet = true
strict_mode = false

[keybindings]
quit = "q"
help = "?"
menu = "Esc"
restart = "Ctrl+r"
```

## 🎓 Critères d'Acceptation

- [ ] Configuration chargée au démarrage
- [ ] Thème changeable depuis l'app
- [ ] 3+ thèmes disponibles
- [ ] Options sauvegardées automatiquement
- [ ] Écran de config accessible
- [ ] Navigation dans les options
- [ ] Valeurs modifiables
- [ ] Réinitialisation aux valeurs par défaut

## 📝 Notes

**Temps estimé:** 4-5 heures

**Emplacement config:**
- Linux: ~/.config/azerty-trainer/
- macOS: ~/Library/Application Support/azerty-trainer/
- Windows: %APPDATA%\azerty-trainer\

**Prochaine étape:** Tests et polish final.
