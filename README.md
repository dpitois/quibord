# Quibord (quibord-rs)

**Apprenez QWERTY et Vim en même temps, directement dans votre terminal.**

[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-1.0.0-green.svg)](docs/CHANGELOG.md)

---

## 🎯 Pourquoi ce projet ?

Vous êtes développeur français, habitué au clavier AZERTY et à VS Code. Vous souhaitez passer à QWERTY pour le code et découvrir Vim pour votre productivité.

Quibord vous accompagne dans ces **deux transitions en parallèle**, de manière progressive et structurée.

---

## ✨ Fonctionnalités clés

- **🎹 30 leçons structurées** : 10 niveaux QWERTY + 20 niveaux Vim
- **🖥️ Clavier visuel interactif** : Affichage temps réel des touches et erreurs
- **📊 Statistiques détaillées** : WPM, précision, heatmap des erreurs, streaks
- **⚡ Mode combiné** : Défis de refactorisation mélangeant QWERTY et Vim
- **🚫 Strict Mode** : Force l'utilisation des touches hjkl en bloquant les flèches et la souris
- **🔊 Retour sonore mécanique** : Sons de clics de clavier configurables
- **🏖️ Sandbox** : Pratique libre avec vos propres fichiers
- **🎨 Thèmes multiples** : Dracula, Gruvbox, Nord, Monokai, Solarized...
- **🖥️ Cross-platform** : Linux, macOS, Windows

---

## 🚀 Installation

### Prérequis

- [Rust](https://www.rust-lang.org/tools/install) 1.70 ou supérieur
- Un terminal supportant Unicode

### Depuis les sources

```bash
# Cloner le repo
git clone https://github.com/yourusername/quibord.git
cd quibord/quibord-rs

# Compiler en release
cargo build --release

# Lancer
./target/release/quibord-rs
```

### Binaires pré-compilés

Téléchargez les binaires depuis [Releases](../../releases) (bientôt disponible)

---

## 🎮 Utilisation rapide

```bash
# Lancer l'application
./quibord-rs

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
- **[📋 Itérations](iterations/)** - 25 itérations de développement détaillées
- **[⚙️ AGENTS.md](AGENTS.md)** - Guidelines de code et commandes

---

## 🖼️ Aperçu

```
┌───────────────────────────────────────────────────────────────────────────┐
│  Quibord                    WPM: 45    Accuracy: 96%    Progress: 3/10   │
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
quibord/
├── quibord-rs/             # Application Rust (Ratatui)
├── quibord-net/            # Application .NET 10 (Spectre.Console)
├── quibord-go/             # Application Go (Bubble Tea)
├── docs/                   # Documentation commune
├── iterations/             # Itérations de développement
├── build-rust.sh           # Script de build multi-plateforme (Rust)
├── build-dotnet.sh         # Script de build multi-plateforme (.NET)
├── build-go.sh             # Script de build multi-plateforme (Go)
└── README.md
```

## 📦 Build & Release

Des scripts à la racine permettent de générer des archives pour Linux et Windows dans le dossier `releases/` :

```bash
# Pour la version Rust
./build-rust.sh

# Pour la version .NET
./build-dotnet.sh

# Pour la version Go
./build-go.sh
```

---

## 🎮 Modes d'entraînement

### QWERTY Training
- **Niveaux 1-3** : Home row, Top row, Bottom row
- **Niveau 4** : Nombres et symboles
- **Niveau 5** : Touches problématiques (A↔Q, Z↔W, M)
- **Niveaux 6-10** : Mots français et snippets de code

### Vim Training
- **Niveaux 1-5** : Navigation complète (hjkl, mots, lignes, écran, fichier)
- **Niveaux 6-10** : Édition basique (modes d'insertion, suppression, changement)
- **Niveaux 11-15** : Objets textuels (iw, i", i(, i{, it)
- **Niveaux 16-20** : Avancé (recherche, substitution, macros, mode visuel)

### Sandbox Mode
- Pratique libre avec vos propres fichiers
- Exemples de code intégrés
- Statistiques en temps réel

---

## 🎯 Roadmap

### ✅ Itérations Complétées

- [x] **Itération 1-15** : Fondation, UI, Statistiques, Vim de base, Sandbox, Configuration.
- [x] **Itération 16-20** : Refonte du Dashboard, Clavier réaliste, Raffinement des leçons.
- [x] **Itération 21-25** : Mode Combiné, Sons mécaniques, Curriculum complet (30 leçons), Mode Strict.
- [x] **Itération 26** : Portage vers **.NET 10 & Spectre.Console** (Parité fonctionnelle).
- [x] **Itération 27** : Infrastructure de tests unitaires et couverture des moteurs .NET.
- [x] **Itération 28** : Portage vers **Go & Bubble Tea** (Parité fonctionnelle).

---

## 🛠️ Stack technique

- **Rust** (Ratatui), **.NET 10** (Spectre.Console) & **Go** (Bubble Tea)
- **Crossterm / Bubble Tea** : Gestion du terminal
- **Rodio** : Gestion de l'audio (Rust)
- **Tomlyn / Serde / go-toml** : Sérialisation TOML
- **xUnit / testing** : Tests (.NET / Go)

---

## 🤝 Contribution

Les contributions sont les bienvenues ! Consultez [CONTRIBUTING.md](docs/CONTRIBUTING.md) pour les guidelines.

---

## 📄 Licence

Ce projet est sous licence MIT - voir le fichier [LICENSE](LICENSE) pour plus de détails.

---

## 🙏 Remerciements

- Construit avec [Ratatui](https://github.com/ratatui-org/ratatui)
- Inspiré par [TypeRacer](https://play.typeracer.com/) et [keybr](https://www.keybr.com/)
- Leçons Vim inspirées par le `vimtutor` et [Vim Adventures](https://vim-adventures.com/)

---

## 💬 Support

- 🐛 [Signaler un bug](../../issues)
- 💡 [Proposer une fonctionnalité](../../discussions)
- 📖 [Consulter la documentation](docs/USER_GUIDE.md)

---

**Prêt à passer à QWERTY et Vim ?** 🚀

Commencez par lire le [Guide Utilisateur](docs/USER_GUIDE.md) ou lancez directement `cargo run` !
