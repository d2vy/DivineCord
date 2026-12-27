// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! "Check for Updates": asks GitHub for DivineCord's newest release and says
//! whether it is newer than this one. It never downloads or installs anything.

use std::sync::Mutex;
use std::time::Duration;

pub const RELEASES_PAGE: &str = "https://github.com/d2vy/DivineCord/releases";
const LATEST: &str = "https://api.github.com/repos/d2vy/DivineCord/releases/latest";

#[derive(Clone)]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Failed(String),
}

static STATE: Mutex<State> = Mutex::new(State::Idle);

pub fn state() -> State {
    STATE.lock().map(|s| s.clone()).unwrap_or(State::Idle)
}

fn set(s: State) {
    if let Ok(mut g) = STATE.lock() {
        *g = s;
    }
}

fn newer(tag: &str, current: &str) -> bool {
    let parse = |s: &str| s.trim_start_matches('v').split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).map(|p| p.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    parse(tag) > parse(current)
}

/// Looks for a newer release in the background.
pub fn start(ctx: eframe::egui::Context) {
    if matches!(state(), State::Checking) {
        return;
    }
    set(State::Checking);
    std::thread::spawn(move || {
        let result: Result<State, String> = (|| {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
            rt.block_on(async {
                let client = reqwest::Client::builder().user_agent("DivineCord").timeout(Duration::from_secs(15)).build().map_err(|e| e.to_string())?;
                let resp = client.get(LATEST).send().await.map_err(|e| e.to_string())?;
                if resp.status().as_u16() == 404 {
                    return Ok(State::Failed("no release published yet".to_string()));
                }
                if !resp.status().is_success() {
                    return Err(format!("GitHub answered {}", resp.status()));
                }
                let body = resp.text().await.map_err(|e| e.to_string())?;
                let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
                let tag = json["tag_name"].as_str().unwrap_or_default().to_string();
                if !tag.is_empty() && newer(&tag, env!("CARGO_PKG_VERSION")) {
                    Ok(State::Available(tag))
                } else {
                    Ok(State::UpToDate)
                }
            })
        })();
        set(result.unwrap_or_else(State::Failed));
        ctx.request_repaint();
    });
}

/// The words on the settings row.
pub fn label() -> String {
    match state() {
        State::Idle => "Check for Updates".to_string(),
        State::Checking => "Checking for updates…".to_string(),
        State::UpToDate => format!("Up to date (v{})", env!("CARGO_PKG_VERSION")),
        State::Available(v) => format!("Update available: {v}. Open it"),
        State::Failed(e) => format!("Couldn't check: {e}"),
    }
}
