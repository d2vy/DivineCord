// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! What YOU see when someone is typing: "Nesreen is yapping...". Only this app
//! changes. Discord sends "is typing" for everyone, and other people's apps say
//! whatever they always say, so a word picked here is never shown to them.

use std::sync::{OnceLock, RwLock};

fn cell() -> &'static RwLock<String> {
    static WORD: OnceLock<RwLock<String>> = OnceLock::new();
    WORD.get_or_init(|| {
        let saved = crate::paths::config_dir().and_then(|d| std::fs::read_to_string(d.join("typing_word.txt")).ok()).unwrap_or_default();
        RwLock::new(saved.trim().chars().take(30).collect())
    })
}

/// The chosen word or phrase ("yapping"), if one is set.
pub fn custom() -> Option<String> {
    let w = cell().read().ok()?.clone();
    (!w.trim().is_empty() && w.trim() != "typing").then_some(w)
}

pub fn set(word: &str) {
    let word: String = word.trim().chars().take(30).collect();
    if let Ok(mut w) = cell().write() {
        *w = word.clone();
    }
    if let Some(d) = crate::paths::config_dir() {
        let _ = std::fs::write(d.join("typing_word.txt"), word);
    }
}

/// " is typing…" / " are typing…", in the chosen word.
pub fn line(plural: bool) -> String {
    match custom() {
        Some(w) => format!(" {} {w}…", if plural { "are" } else { "is" }),
        None => crate::i18n::tr(if plural { " are typing…" } else { " is typing…" }).to_string(),
    }
}

/// "Several people are typing…", in the chosen word.
pub fn several() -> String {
    match custom() {
        Some(w) => format!("Several people are {w}…"),
        None => crate::i18n::tr("Several people are typing…").to_string(),
    }
}
