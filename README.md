# AZERTY → QWERTY + Vim Trainer

**Apprenez QWERTY et Vim en même temps, directement dans votre terminal.**

---

## 🎯 Pourquoi ce projet ?

Vous êtes développeur français, habitué au clavier AZERTY et à VS Code. Vous souhaitez passer à QWERTY pour le code et découvrir Vim pour votre productivité.

Ce projet vous accompagne dans ces **deux transitions en parallèle**, de manière progressive et structurée.

---

## ✨ Fonctionnalités clés

- **30 leçons structurées** : 10 niveaux QWERTY + 20 niveaux Vim
- **Clavier visuel interactif** : Affichage temps réel des touches et erreurs
- **Statistiques détaillées** : WPM, précision, heatmap des erreurs, streaks
- **Mode combiné** : Entraînement QWERTY + Vim en même temps
- **Sandbox** : Pratique libre avec vos propres fichiers
- **Thèmes multiples** : Dracula, Gruvbox, Nord...

---

## 🚀 Démarrage rapide

```bash
# Cloner le repo
git clone <repo-url>
cd azerty-to-qwerty-tui

# Installer Rust (si pas déjà fait)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Lancer le développement
cargo run
```

---

## 📚 Documentation

- **[SPECS.md](SPECS.md)** : Architecture complète et spécifications
- **[iterations/](iterations/)** : 15 itérations de développement détaillées
- **[AGENTS.md](AGENTS.md)** : Guidelines de code et commandes

---

## 🏗️ Structure du projet

```
├── SPECS.md              # Architecture et spécifications
├── AGENTS.md             # Guidelines de développement
├── iterations/           # 15 itérations de développement
│   ├── 0001_project_setup.md
│   ├── 0002_terminal_basics.md
│   └── ...
├── src/                  # Code source (à créer)
│   ├── main.rs
│   ├── app.rs
│   ├── ui/
│   ├── modes/
│   └── models/
├── data/                 # Données des leçons
│   └── lessons/
├── config/               # Configuration
└── Cargo.toml            # Dépendances Rust
```

---

## 🎮 Contribuer au Vibe Coding

Ce projet est conçu pour être développé **itération par itération** avec une IA CLI :

1. Commencez par lire `iterations/0001_project_setup.md`
2. Suivez les instructions étape par étape
3. Chaque itération est un livrable démontrable
4. Validez avec les critères d'acceptation

### Workflow recommandé

```bash
# 1. Lire l'itération courante
cat iterations/0001_project_setup.md

# 2. Implémenter
# (suivre les instructions du fichier)

# 3. Tester
cargo test
cargo run

# 4. Valider les critères d'acceptation
# Passer à l'itération suivante
```

---

## 🛠️ Stack technique

- **Rust** 2021
- **Ratatui** : Framework TUI
- **Crossterm** : Gestion du terminal
- **Serde** : Sérialisation
- **TOML** : Configuration et leçons

---

## 📊 Progression des leçons

### Phase 1 : QWERTY (Niveaux 1-10)
- 1 : Home row (ASDF JKL;)
- 5 : Touches problématiques (A↔Q, Z↔W, M)
- 10 : Code snippets

### Phase 2 : Vim (Niveaux 11-30)
- 11-15 : Navigation (hjkl, w, b, e, gg, G)
- 16-20 : Édition (i, d, c, y, p, u)
- 21-25 : Text objects (iw, i", i{)
- 26-30 : Avancé (/search, :s, macros)

---

## 🎯 Roadmap

### ✅ Itérations Complétées

- [x] **Itération 1** : Initialisation du projet (Cargo, structure, dépendances)
- [x] **Itération 2** : Gestion du terminal (mode raw, alternate screen, events)
- [x] **Itération 3** : Intégration Ratatui (layouts, widgets, styles)
- [x] **Itération 4** : Widget clavier visuel interactif QWERTY
- [x] **Itération 5** : Structure des leçons et chargement TOML
- [x] **Itération 6** : Mode QWERTY basique (saisie, WPM, précision)
- [x] **Itération 7** : Système de statistiques (persistance JSON, heatmap, streaks)
- [x] **Itération 8** : Vim introduction et navigation (hjkl)
- [x] **Itération 9** : Vim édition (insertion, suppression, changement, undo/redo)
- [x] **Itération 10** : Vim text objects (iw, a", i{, etc.)
- [x] **Itération 11** : Vim avancé (recherche, substitutions)
- [x] **Itération 12** : Sandbox mode (fichiers, macros)
- [x] **Itération 13** : Configuration et personnalisation (thèmes, paramètres)
- [x] **Itération 14** : Tests et polish (66 tests, documentation, optimisations)

### 🚧 Itérations en Cours / À Venir

- [ ] **Itération 15** : Release

---

## 🤝 Contribution

Les contributions sont les bienvenues ! Ce projet est parfait pour :
- Apprendre Rust avec un projet concret
- Découvrir le développement TUI
- Pratiquer le "vibe coding" avec IA

---

## 📄 Licence

MIT License - Voir fichier LICENSE

---

**Prêt à coder ?** Commencez par `iterations/0001_project_setup.md` 🚀
