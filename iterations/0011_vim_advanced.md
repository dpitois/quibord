# Itération 0011: Vim Avancé et Mode Combiné

## 📋 Objectifs

Implémenter les fonctionnalités Vim avancées :
- Recherche (/pattern, n, N)
- Substitution (:s/old/new/g)
- Macros (qa...q, @a)
- Mode Combiné QWERTY + Vim
- Challenges de refactoring

## 🎯 Livrable

Un mode avancé où l'utilisateur peut :
- Utiliser la recherche et remplacement
- Enregistrer et rejouer des macros
- Passer au mode Combiné QWERTY+Vim
- Compléter des challenges complexes
- Voir l'efficacité Vim en temps réel

## ✅ Tâches Techniques

### 1. Implémenter la recherche
```rust
pub struct SearchState {
    pub pattern: String,
    pub matches: Vec<(usize, usize)>,
    pub current_match: usize,
    pub is_searching: bool,
}

impl SearchState {
    pub fn new() -> Self {
        Self {
            pattern: String::new(),
            matches: Vec::new(),
            current_match: 0,
            is_searching: false,
        }
    }
    
    pub fn execute_search(&mut self, content: &[String]) {
        self.matches.clear();
        for (line_idx, line) in content.iter().enumerate() {
            let mut search_start = 0;
            while let Some(pos) = line[search_start..].find(&self.pattern) {
                let actual_pos = search_start + pos;
                self.matches.push((line_idx, actual_pos));
                search_start = actual_pos + 1;
            }
        }
        self.current_match = 0;
        self.is_searching = false;
    }
}
```

### 2. Implémenter les macros
```rust
pub struct MacroRecorder {
    pub is_recording: bool,
    pub current_register: Option<char>,
    pub registers: HashMap<char, Vec<KeyEvent>>,
}

impl MacroRecorder {
    pub fn start_recording(&mut self, register: char) {
        self.is_recording = true;
        self.current_register = Some(register);
        self.registers.insert(register, Vec::new());
    }
    
    pub fn stop_recording(&mut self) {
        self.is_recording = false;
        self.current_register = None;
    }
}
```

### 3. Mode Combiné
```rust
pub struct CombinedMode {
    vim_editor: VimEditor,
    challenge: CombinedChallenge,
    efficiency_score: f32,
}

pub struct CombinedChallenge {
    pub title: String,
    pub initial_content: Vec<String>,
    pub target_content: Vec<String>,
    pub expected_commands: Vec<String>,
}
```

### 4. Challenges de refactoring
```toml
id = "combined_01"
title = "Replace var with const"
description = "Refactor code using Vim motions efficiently"

[challenge]
initial_content = '''var x = 10;
var y = 20;
var z = x + y;'''

target_content = '''const x = 10;
const y = 20;
const z = x + y;'''

optimal_solution = [
    "gg", "*", "cw", "const", "Esc", "n", ".", "n", "."
]
```

## 🎓 Critères d'Acceptation

- [ ] Recherche /pattern fonctionne
- [ ] n/N naviguent entre les matches
- [ ] :s/old/new/g fonctionne
- [ ] qa...q enregistre une macro
- [ ] @a rejoue la macro
- [ ] Mode combiné disponible
- [ ] Score d'efficacité calculé
- [ ] Challenges avec solution optimale

## 📝 Notes

**Temps estimé:** 6-8 heures

**Prochaine étape:** Mode sandbox et pratique libre.
