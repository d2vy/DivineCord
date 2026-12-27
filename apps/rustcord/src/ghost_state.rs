// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! "Mark as UnGhosted": the DMs whose ghost you cleared, and the last message each had
//! then. A ghost stays gone until they write something newer that waits for you.

use discord::model::Id;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

fn file() -> Option<std::path::PathBuf> {
    crate::paths::config_dir().map(|d| d.join("unghosted.txt"))
}

fn cell() -> &'static Mutex<HashMap<u64, u64>> {
    static CLEARED: OnceLock<Mutex<HashMap<u64, u64>>> = OnceLock::new();
    CLEARED.get_or_init(|| {
        let mut map = HashMap::new();
        if let Some(text) = file().and_then(|p| std::fs::read_to_string(p).ok()) {
            for line in text.lines() {
                if let Some((a, b)) = line.split_once(' ') {
                    if let (Ok(a), Ok(b)) = (a.parse(), b.parse()) {
                        map.insert(a, b);
                    }
                }
            }
        }
        Mutex::new(map)
    })
}

/// Whether the ghost of this DM was cleared at (or after) its last message.
pub fn cleared(channel: Id, last_message: Id) -> bool {
    cell().lock().ok().and_then(|m| m.get(&channel.0).copied()).is_some_and(|at| last_message.0 <= at)
}

/// Clear this DM's ghost until they write again.
pub fn clear(channel: Id, last_message: Id) {
    let Ok(mut map) = cell().lock() else { return };
    map.insert(channel.0, last_message.0);
    if let Some(p) = file() {
        let text: String = map.iter().map(|(a, b)| format!("{a} {b}\n")).collect();
        let _ = std::fs::write(p, text);
    }
}
