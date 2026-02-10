# Itération 0001: Initialisation du Projet

## 📋 Objectifs

Mettre en place la structure de base du projet Rust avec toutes les dépendances nécessaires et valider que l'environnement de développement fonctionne correctement.

## 🎯 Livrable

Un projet Rust compilable avec :
- Structure de dossiers complète
- Dépendances configurées (Ratatui, Crossterm, Serde, etc.)
- Programme "Hello World" fonctionnel dans le terminal
- Build successful en mode release

## ✅ Tâches Techniques

### 1. Création du projet
```bash
cargo new azerty-to-qwerty-tui --name azerty_trainer
cd azerty-to-qwerty-tui
```

### 2. Configuration Cargo.toml
```toml
[package]
name = "azerty-trainer"
version = "0.1.0"
edition = "2021"
authors = ["Your Name"]
description = "AZERTY to QWERTY transition trainer with Vim motions"

[dependencies]
ratatui = "0.24"
crossterm = "0.27"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"
chrono = { version = "0.4", features = ["serde"] }
anyhow = "1.0"
directories = "5.0"
unicode-width = "0.1"
```

### 3. Structure des dossiers
```
src/
├── main.rs
├── app.rs
├── config.rs
├── ui/
│   ├── mod.rs
│   ├── layout.rs
│   └── widgets/
│       └── mod.rs
├── modes/
│   └── mod.rs
├── models/
│   └── mod.rs
├── input.rs
└── utils.rs
data/
├── lessons/
│   ├── qwerty/
│   └── vim/
└── stats/
config/
└── default.toml
```

### 4. Code initial main.rs
```rust
use anyhow::Result;
use std::io;

fn main() -> Result<()> {
    println!("AZERTY → QWERTY + Vim Trainer");
    println!("Version 0.1.0");
    println!("Press Enter to exit...");
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    Ok(())
}
```

### 5. Création des modules vides
Créer tous les fichiers .rs avec contenu minimal :
```rust
// app.rs
pub struct App;

// config.rs  
pub struct Config;

// etc.
```

### 6. Test de compilation
```bash
cargo build
cargo build --release
```

## 🎓 Critères d'Acceptation

- [x] `cargo build` réussit sans erreur
- [x] `cargo run` affiche le message de bienvenue
- [x] Tous les fichiers de la structure existent
- [x] Dépendances téléchargées et compilées
- [x] Pas de warnings critiques

**✅ Itération validée le 10/02/2026**

## 📚 Ressources

- [Rust Book - Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [Cargo Book](https://doc.rust-lang.org/cargo/index.html)
- [Ratatui Installation](https://ratatui.rs/installation/)

## 📝 Notes pour le Développeur

**Temps estimé:** 30 minutes

**Conseils:**
- Vérifiez que Rust est à jour : `rustup update`
- Installez clippy pour les warnings : `rustup component add clippy`
- Configurez votre IDE (VS Code + rust-analyzer recommandé)

**Prochaine étape:** Une fois cette itération validée, on passera à la gestion du terminal.
