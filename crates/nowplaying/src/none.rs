// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! Systems without media controls DivineCord can read: nothing plays.

use crate::{Cover, Notify};
use std::sync::Arc;

pub(crate) struct Watcher;

impl Watcher {
    pub(crate) fn start(_notify: Arc<Notify>) -> Option<Watcher> {
        None
    }

    pub(crate) fn cover(&self, _player: &str) -> Option<Cover> {
        None
    }
}

pub(crate) fn window_titles() -> Vec<String> {
    Vec::new()
}
