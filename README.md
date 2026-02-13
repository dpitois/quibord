# AZERTY → QWERTY + Vim Trainer

**Apprenez QWERTY et Vim en même temps, directement dans votre terminal.**

[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.1.0-green.svg)](docs/CHANGELOG.md)

---

## 🎯 Pourquoi ce projet ?

Vous êtes développeur français, habitué au clavier AZERTY et à VS Code. Vous souhaitez passer à QWERTY pour le code et découvrir Vim pour votre productivité.

Ce projet vous accompagne dans ces **deux transitions en parallèle**, de manière progressive et structurée.

---

## ✨ Fonctionnalités clés

- **🎹 20 leçons structurées** : 2 niveaux QWERTY + 18 niveaux Vim
- **🖥️ Clavier visuel interactif** : Affichage temps réel des touches et erreurs
- **📊 Statistiques détaillées** : WPM, précision, heatmap des erreurs, streaks
- **⚡ Mode combiné** : Entraînement QWERTY + Vim en même temps
- **🏖️ Sandbox** : Pratique libre avec vos propres fichiers
- **🎨 Thèmes multiples** : Dracula, Gruvbox, Nord...
- **🖥️ Cross-platform** : Linux, macOS, Windows

---

## 🚀 Installation

### Prérequis

- [Rust](https://www.rust-lang.org/tools/install) 1.70 ou supérieur
- Un terminal supportant Unicode

### Depuis les sources

```bash
# Cloner le repo
git clone https://github.com/yourusername/azerty-trainer.git
cd azerty-trainer/azerty-to-qwerty-tui

# Compiler en release
cargo build --release

# Lancer
./target/release/azerty-trainer
```

### Binaires pré-compilés

Téléchargez les binaires depuis [Releases](../../releases) (bientôt disponible)

---

## 🎮 Utilisation rapide

```bash
# Lancer l'application
./azerty-trainer

# Navigation : flèches ou hjkl
# Sélection : Entrée
# Aide : ?
# Quitter : q
```

---

## 📚 Documentation

- **[📖 Guide Utilisateur](docs/USER_GUIDE.md)** - Documentation complète d'utilisation
- **[📝 Changelog](docs/CHANGELOG.md)** - Historique des versions
- **[🤝 Contribuer](docs/CONTRIBUTING.md)** - Guide de contribution
- **[🏗️ SPECS.md](SPECS.md)** - Architecture et spécifications techniques
- **[📋 Itérations](iterations/)** - 15 itérations de développement détaillées
- **[⚙️ AGENTS.md](AGENTS.md)** - Guidelines de code et commandes

---

## 🖼️ Aperçu

```
┌───────────────────────────────────────────────────────────────────────────┐
│  AZERTY → QWERTY Trainer    WPM: 45    Accuracy: 96%    Progress: 3/10   │
├───────────────────────────────────────────────────────────────────────────┤
│                                                                           │
│  Target: The quick brown fox jumps over the lazy dog                      │
│  ─────────────────────────────────────────────────────                    │
│  Input:   The quick brown fo                                              │
│           ─────────────────                                               │
│           ✓✓✓ ✓✓✓✓✓ ✓✓✓✓✓ ✓✓                                              │
│                                                                           │
│  ┌─────────────────────────────────────────────────────────────────────┐  │
│  │  `  1  2  3  4  5  6  7  8  9  0  -  =  ←                          │  │
│  │  ⇥  Q  W  E  R  T  Y  U  I  O  P  [  ]  \                          │  │
│  │  ⇪  A  S  D  F  G  H  J  K  L  ;  '  ↵                             │  │
│  │  ⇧  Z  X  C  V  B  N  M  ,  .  /  ⇧                                │  │
│  └─────────────────────────────────────────────────────────────────────┘  │
│                                                                           │
│  [↑↓] Navigate  [Enter] Select  [Tab] Toggle Keyboard  [?] Help  [q] Quit │
└───────────────────────────────────────────────────────────────────────────┘
```

---

## 🏗️ Structure du projet

```
azerty-trainer/
├── azerty-to-qwerty-tui/   # Application Rust
│   ├── src/
│   │   ├── main.rs         # Point d'entrée
│   │   ├── app.rs          # État de l'application
│   │   ├── ui/             # Composants UI
│   │   ├── modes/          # Modes (QWERTY, Vim, etc.)
│   │   └── ...
│   ├── data/               # Données des leçons
│   └── Cargo.toml
├── docs/                   # Documentation
│   ├── USER_GUIDE.md
│   ├── CONTRIBUTING.md
│   └── CHANGELOG.md
├── iterations/             # Itérations de développement
├── SPECS.md               # Spécifications
├── LICENSE                # Licence MIT
└── README.md              # Ce fichier
```

---

## 🎮 Modes d'entraînement

### QWERTY Training
- **Niveau 1** : Home row (ASDF JKL;)
- **Niveau 2** : Home row + touches de base

### Vim Training
- **Niveaux 1-5** : Navigation (hjkl, w, b, e, gg, G)
- **Niveaux 6-10** : Édition (i, d, c, y, p, u)
- **Niveaux 11-15** : Text objects (iw, i", i{)
- **Niveaux 16-18** : Avancé (/search, :s, macros)

### Sandbox Mode
- Pratique libre avec vos propres fichiers
- Exemples de code intégrés
- Statistiques en temps réel

---

## 🎯 Roadmap

### ✅ Itérations Complétées

- [x] **Itération 1** : Initialisation du projet
- [x] **Itération 2** : Gestion du terminal
- [x] **Itération 3** : Intégration Ratatui
- [x] **Itération 4** : Widget clavier visuel
- [x] **Itération 5** : Structure des leçons
- [x] **Itération 6** : Mode QWERTY basique
- [x] **Itération 7** : Système de statistiques
- [x] **Itération 8** : Vim navigation
- [x] **Itération 9** : Vim édition
- [x] **Itération 10** : Vim text objects
- [x] **Itération 11** : Vim avancé
- [x] **Itération 12** : Sandbox mode
- [x] **Itération 13** : Configuration
- [x] **Itération 14** : Tests et polish
- [x] **Itération 15** : Release et documentation

---

## 🛠️ Stack technique

- **Rust** 2021
- **Ratatui** : Framework TUI
- **Crossterm** : Gestion du terminal
- **Serde** : Sérialisation
- **TOML** : Configuration et leçons

---

## 🤝 Contribution

Les contributions sont les bienvenues ! Consultez [CONTRIBUTING.md](docs/CONTRIBUTING.md) pour les guidelines.

### Workflow rapide

```bash
# 1. Fork et clone
git clone https://github.com/YOUR_USERNAME/azerty-trainer.git

# 2. Build et test
cd azerty-trainer/azerty-to-qwerty-tui
cargo build
cargo test

# 3. Créer une branche
git checkout -b feature/ma-feature

# 4. Commiter et pousser
git commit -m "feat: ajout de ma feature"
git push origin feature/ma-feature

# 5. Créer une Pull Request
```

---

## 📄 Licence

Ce projet est sous licence MIT - voir le fichier [LICENSE](LICENSE) pour plus de détails.

---

## 🙏 Remerciements

- Construit avec [Ratatui](https://github.com/ratatui-org/ratatui)
- Inspiré par [TypeRacer](https://play.typeracer.com/) et [keybr](https://www.keybr.com/)
- Leçons Vim basées sur [Vim Adventures](https://vim-adventures.com/)

---

## 💬 Support

- 🐛 [Signaler un bug](../../issues)
- 💡 [Proposer une fonctionnalité](../../discussions)
- 📖 [Consulter la documentation](docs/USER_GUIDE.md)

---

**Prêt à passer à QWERTY et Vim ?** 🚀

Commencez par lire le [Guide Utilisateur](docs/USER_GUIDE.md) ou lancez directement `cargo run` !
