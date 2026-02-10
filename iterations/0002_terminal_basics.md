# Itération 0002: Gestion du Terminal

## 📋 Objectifs

Implémenter la gestion basique du terminal avec Crossterm : mode raw, alternate screen, et gestion des événements clavier fondamentaux.

## 🎯 Livrable

Un programme qui :
- Passe en mode terminal raw (sans echo des touches)
- Utilise l'alternate screen (ne pollue pas le terminal)
- Capture les événements clavier
- Permet de quitter proprement avec 'q'
- Gère le redimensionnement de fenêtre

## ✅ Tâches Techniques

### 1. Créer terminal.rs
```rust
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand, QueueableCommand,
};
use std::io::{self, stdout, Write};

pub struct Terminal;

impl Terminal {
    pub fn init() -> io::Result<()> {
        enable_raw_mode()?;
        stdout().execute(EnterAlternateScreen)?;
        Ok(())
    }
    
    pub fn cleanup() -> io::Result<()> {
        stdout().execute(LeaveAlternateScreen)?;
        disable_raw_mode()?;
        Ok(())
    }
}
```

### 2. Implémenter la boucle d'événements
```rust
// src/main.rs
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent};

fn main() -> Result<()> {
    terminal::Terminal::init()?;
    
    let result = run_app();
    
    terminal::Terminal::cleanup()?;
    result
}

fn run_app() -> Result<()> {
    loop {
        // Afficher quelque chose
        print!("\rAppuyez sur 'q' pour quitter...");
        io::stdout().flush()?;
        
        if let Event::Key(key_event) = event::read()? {
            match key_event.code {
                KeyCode::Char('q') => break,
                KeyCode::Char(c) => {
                    print!("\rVous avez appuyé sur: {}", c);
                    io::stdout().flush()?;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
```

### 3. Gestion des erreurs et cleanup
```rust
// S'assurer que le terminal est toujours restauré
// même en cas de panique
use std::panic;

fn main() -> Result<()> {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = terminal::Terminal::cleanup();
        original_hook(info);
    }));
    
    // ... reste du code
}
```

### 4. Gestion du redimensionnement
```rust
fn run_app() -> Result<()> {
    let mut size = terminal::size()?;
    
    loop {
        if let Event::Resize(new_width, new_height) = event::read()? {
            size = (new_width, new_height);
            println!("\rNouvelle taille: {}x{}", new_width, new_height);
        }
        // ...
    }
}
```

## 🎓 Critères d'Acceptation

- [x] Le programme démarre en plein écran alternatif
- [x] Les touches tapées ne s'affichent pas (mode raw actif)
- [x] Appuyer sur 'q' quitte proprement
- [x] Le terminal est restauré après sortie
- [x] Les autres touches affichent un message
- [x] Redimensionner la fenêtre affiche la nouvelle taille
- [x] Pas de pollution du terminal historique après sortie

**✅ Itération validée le 10/02/2026**

## 📚 Ressources

- [Crossterm Documentation](https://docs.rs/crossterm/latest/crossterm/)
- [Ratatui Hello World](https://ratatui.rs/tutorials/hello-world/)
- [Terminal Raw Mode Explained](https://docs.rs/crossterm/latest/crossterm/terminal/index.html)

## 📝 Notes pour le Développeur

**Temps estimé:** 1-2 heures

**Points d'attention:**
- Toujours appeler cleanup() même en cas d'erreur
- Utiliser `?` pour propager les erreurs proprement
- Tester CTRL+C pour s'assurer que le terminal est restauré
- En cas de problème, utiliser `reset` dans le terminal

**Debugging:**
```bash
# Si le terminal est corrompu
reset
# ou
stty sane
```

**Prochaine étape:** Intégration de Ratatui pour le rendu d'interface.
