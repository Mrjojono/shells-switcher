//! Raccourcis déclarés par les adaptateurs. Une correction proposée est un plan :
//! elle n'écrit aucun fichier.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct StoredBinding {
    pub id: String,
    pub component: String,
    pub combo: String,
    pub action: String,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyFinding {
    pub left: String,
    pub right: String,
    pub combo: String,
    pub class: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyReport {
    pub bindings: Vec<StoredBinding>,
    pub findings: Vec<KeyFinding>,
    pub proposal: Vec<String>,
    pub writes_active_files: bool,
}

pub fn report() -> KeyReport {
    let bindings = declared();
    let findings = classify(&bindings);
    let proposal = findings
        .iter()
        .filter(|finding| finding.class == "conflit réel" || finding.class == "conflit potentiel")
        .map(|finding| {
            format!(
                "proposition : retirer {} ou {}, combinaison {}",
                finding.left, finding.right, finding.combo
            )
        })
        .collect();
    KeyReport {
        bindings,
        findings,
        proposal,
        writes_active_files: false,
    }
}

pub fn declared() -> Vec<StoredBinding> {
    vec![
        binding("kitty.copy", "terminal.kitty", "ctrl+shift+c", "copy", "terminal"),
        binding("kitty.paste", "terminal.kitty", "ctrl+shift+v", "paste", "terminal"),
        binding("zsh.copy", "shell.zsh", "control+shift+c", "copy", "shell"),
    ]
}

pub fn classify(bindings: &[StoredBinding]) -> Vec<KeyFinding> {
    let mut findings = Vec::new();
    for binding in bindings {
        let (combo, known) = normalize(&binding.combo);
        if !known {
            findings.push(KeyFinding {
                left: binding.id.clone(),
                right: String::new(),
                combo,
                class: "inconnu".into(),
            });
        }
    }
    for left in 0..bindings.len() {
        for right in (left + 1)..bindings.len() {
            let (left_combo, left_known) = normalize(&bindings[left].combo);
            let (right_combo, right_known) = normalize(&bindings[right].combo);
            if !left_known || !right_known || left_combo != right_combo {
                continue;
            }
            let class = if bindings[left].component == bindings[right].component
                && bindings[left].action == bindings[right].action
            {
                "doublon non conflictuel"
            } else if bindings[left].component == bindings[right].component {
                "conflit réel"
            } else {
                "conflit potentiel"
            };
            findings.push(KeyFinding {
                left: bindings[left].id.clone(),
                right: bindings[right].id.clone(),
                combo: left_combo,
                class: class.into(),
            });
        }
    }
    findings
}

pub fn normalize(combo: &str) -> (String, bool) {
    if combo.trim().is_empty() {
        return (String::new(), false);
    }
    let mut modifiers = Vec::new();
    let mut key = String::new();
    let mut known = true;
    for part in combo.split('+') {
        let token = part.trim().to_ascii_lowercase();
        if token.is_empty() {
            known = false;
            continue;
        }
        match token.as_str() {
            "ctrl" | "control" => modifiers.push("ctrl"),
            "shift" => modifiers.push("shift"),
            "alt" | "option" => modifiers.push("alt"),
            "super" | "meta" | "cmd" | "win" => modifiers.push("super"),
            other if other.len() == 1 && other.chars().all(|item| item.is_ascii_alphanumeric()) => {
                if !key.is_empty() {
                    known = false;
                }
                key = other.to_string();
            }
            _ => known = false,
        }
    }
    if key.is_empty() {
        known = false;
    }
    modifiers.sort_unstable();
    modifiers.dedup();
    let mut normalized = modifiers.join("+");
    if !key.is_empty() {
        if !normalized.is_empty() {
            normalized.push('+');
        }
        normalized.push_str(&key);
    }
    (normalized, known)
}

fn binding(id: &str, component: &str, combo: &str, action: &str, scope: &str) -> StoredBinding {
    StoredBinding {
        id: id.to_string(),
        component: component.to_string(),
        combo: combo.to_string(),
        action: action.to_string(),
        scope: scope.to_string(),
    }
}
