// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! Settings → Rencord Plugins. The page opens on a box for each category;
//! a box opens its plugins as tiles, three to a row, and a tile opens the
//! plugin's settings in a window of their own. What's typed in the search
//! box is looked for in every category at once.

use super::button::{Button, Size};
use super::plugin_search::{self, Filter, Hit, Place, Section};
use super::settings::{heading, note, open_folder, setting_widget};
use super::toggle_switch;
use crate::app::DivineCord;
use crate::i18n::{tr, trf};
use crate::style::{bold_font, icon, icon_font, overlay, Theme};
use eframe::egui::{self, pos2, text::LayoutJob, vec2, Align, Align2, Color32, CursorIcon, FontId, Galley, Key, Layout, Painter, Rect, RichText, Sense, Stroke, Ui, UiBuilder};
use rencord::{Category, Entry, SettingValue};
use std::sync::Arc;

/// The space between boxes, and between tiles.
const GAP: f32 = 12.0;
/// The narrowest a box or tile gets before a row holds one fewer.
const MIN_W: f32 = 200.0;
/// A category box's height.
const BOX_H: f32 = 136.0;
/// A plugin tile's height.
const TILE_H: f32 = 136.0;
/// The space inside a box or tile.
const PAD: f32 = 14.0;
/// The plugin window's width.
const WINDOW_W: f32 = 460.0;

/// A category's name, what's in it and its icon.
fn about(section: Section) -> (&'static str, &'static str, &'static str) {
    match section {
        Section::Category(c) => match c {
            Category::Chat => ("Messages", "Writing, sending and reading messages.", icon::CHAT),
            Category::Appearance => ("Appearance", "Names, tags, indicators and the server list.", icon::EYE),
            Category::ServersAndChannels => ("Servers & Channels", "Member counts, server details and hidden channels.", icon::HASH),
            Category::FriendsAndProfiles => ("Friends & Profiles", "Friends, friend requests and profiles.", icon::FRIENDS),
            Category::VoiceAndVideo => ("Voice & Video", "Calls, voice channels and voice messages.", icon::VOICE),
            Category::Media => ("Media", "Images, GIFs, uploads and music.", icon::GIF),
            Category::PrivacyAndSafety => ("Privacy & Safety", "What you share, and what you'd rather not see.", icon::SHIELD),
            Category::Utility => ("Utility", "Handy shortcuts and tools.", icon::BOLT),
        },
        Section::External => ("Your Plugins", "Plugins you added yourself, run in a sandbox.", icon::PLUGIN),
    }
}

/// What a frame on the page asked for, done once it's drawn.
#[derive(Default)]
struct Asked {
    /// Plugins switched on or off, by index.
    toggles: Vec<(usize, bool)>,
    /// Settings changed: the plugin's index, the setting and its new value.
    changes: Vec<(usize, &'static str, SettingValue)>,
    /// A plugin's window to open.
    window: Option<&'static str>,
}

impl DivineCord {
    pub(super) fn plugins_tab(&mut self, ui: &mut Ui, t: &Theme) {
        heading(ui, t, "DivineCord");
        rail_side_row(ui, t);
        ui.label(RichText::new(tr("DivineCord's built-in mod system. Plugins tagged \"Vencord port\" work like the Vencord plugin with the same name.")).color(t.text_muted));
        ui.add_space(12.0);
        // (The plugins from files are counted on the front page: look for them.)
        if !self.rencord.external.scanned {
            if let Some(dir) = crate::paths::config_dir() {
                self.rencord.external.reload(&dir.join("plugins"));
            }
        }
        // The search box and filter, then the suggestions under the box.
        let entries = self.rencord.entries();
        let field = self.plugin_search.bar(ui, t, entries);
        // An Escape the box left (it clears its text first) goes back to the
        // front; an open plugin window takes its own.
        let back_key = self.plugin_search.window.is_none() && !ui.ctx().memory(|m| m.any_popup_open()) && ui.input(|i| i.key_pressed(Key::Escape));
        let hits = self.plugin_search.results(entries);
        self.plugin_search.suggestions(ui, t, field, entries, &hits);
        let words = plugin_search::words(&self.plugin_search.query);
        let filter = self.plugin_search.filter;
        let total = entries.len();
        let summary = if words.is_empty() && filter == Filter::All {
            trf("Plugins: {total} · Enabled: {enabled}", &[("total", &total), ("enabled", &entries.iter().filter(|e| e.enabled).count())])
        } else {
            trf("Plugins: {shown} of {total}", &[("shown", &hits.len()), ("total", &total)])
        };
        ui.add_space(8.0);
        ui.label(RichText::new(summary).size(12.0).color(t.text_muted));
        ui.add_space(12.0);

        let mut asked = Asked::default();
        // Searching (or filtering on the front): what's found, from every
        // category. The open category waits underneath for the search to end.
        if !words.is_empty() || (filter != Filter::All && self.plugin_search.open.is_none()) {
            if hits.is_empty() {
                self.nothing_found(ui, t, !words.is_empty());
            } else {
                tiles(ui, t, &self.plugin_search, entries, &hits, &words, true, &mut asked);
            }
        } else {
            match self.plugin_search.open {
                None => {
                    if let Some(section) = front(ui, t, entries, &self.rencord.external) {
                        self.plugin_search.open = Some(section);
                    }
                }
                Some(section) => {
                    if back_row(ui, t, section) || back_key {
                        self.plugin_search.open = None;
                    }
                    match section {
                        Section::Category(c) => {
                            let found: Vec<Hit> = hits.iter().filter(|h| entries[h.index].meta.category == c).cloned().collect();
                            if found.is_empty() {
                                self.nothing_found(ui, t, false);
                            } else {
                                tiles(ui, t, &self.plugin_search, entries, &found, &words, false, &mut asked);
                            }
                        }
                        Section::External => external_plugins(ui, t, &mut self.rencord.external),
                    }
                }
            }
        }

        // The open plugin's window.
        let entries = self.rencord.entries();
        if let Some(id) = self.plugin_search.window {
            match entries.iter().position(|e| e.meta.id == id) {
                Some(i) => {
                    if plugin_window(ui.ctx(), t, i, &entries[i], &words, &mut asked) {
                        self.plugin_search.window = None;
                    }
                }
                None => self.plugin_search.window = None,
            }
        }
        if asked.window.is_some() {
            self.plugin_search.window = asked.window;
        }
        for (i, on) in asked.toggles {
            self.rencord.set_enabled(i, on);
            // (Switched off, the Spotify player forgets what it showed.)
            if !on && self.rencord.entries().get(i).is_some_and(|e| e.meta.id == rencord::plugins::spotify_controls::ID) {
                self.spotify_panel = Default::default();
            }
        }
        for (i, key, value) in asked.changes {
            self.rencord.set_setting(i, key, value);
        }
    }

    /// Nothing to show: why, and the way back to everything.
    fn nothing_found(&mut self, ui: &mut Ui, t: &Theme, searching: bool) {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            let why = if searching { "No plugins match your search." } else { "No plugins match this filter." };
            ui.label(RichText::new(tr(why)).size(15.0).color(t.header_secondary));
            ui.add_space(10.0);
            if searching && Button::secondary("Clear search").size(Size::Sm).show(ui, t).clicked() {
                self.plugin_search.query.clear();
            }
            if self.plugin_search.filter != Filter::All && Button::secondary("Show all plugins").size(Size::Sm).show(ui, t).clicked() {
                self.plugin_search.filter = Filter::All;
            }
        });
    }
}

/// How many boxes fit side by side in `width`: three at most.
fn columns(width: f32) -> usize {
    (((width + GAP) / (MIN_W + GAP)).floor() as usize).clamp(1, 3)
}

/// Room for `n` cells of `height` across the page, three (or fewer) to a
/// row: each cell's rect.
fn grid(ui: &mut Ui, n: usize, height: f32) -> Vec<Rect> {
    let width = ui.available_width();
    let cols = columns(width);
    let w = (width - GAP * (cols - 1) as f32) / cols as f32;
    let rows = n.div_ceil(cols);
    let (area, _) = ui.allocate_exact_size(vec2(width, rows as f32 * (height + GAP)), Sense::hover());
    (0..n).map(|i| Rect::from_min_size(area.min + vec2((i % cols) as f32 * (w + GAP), (i / cols) as f32 * (height + GAP)), vec2(w, height))).collect()
}

/// A box or tile's card, lighter while the pointer is on it.
fn card(p: &Painter, t: &Theme, rect: Rect, hover: f32) {
    p.rect_filled(rect, 8.0, t.bg_secondary);
    if hover > 0.0 {
        p.rect_filled(rect, 8.0, overlay(0.05 * hover));
    }
    p.rect_stroke(rect.shrink(0.5), 8.0, Stroke::new(1.0_f32, overlay(0.06 + 0.1 * hover)));
}

/// `job` laid out in `rows` lines at most, "…" where it's cut.
fn fit(ui: &Ui, mut job: LayoutJob, rows: usize) -> Arc<Galley> {
    job.wrap.max_rows = rows;
    job.wrap.overflow_character = Some('…');
    ui.fonts(|f| f.layout_job(job))
}

/// The front of the page: a box for each category and one for the plugins
/// from files. Returns the one clicked.
fn front(ui: &mut Ui, t: &Theme, entries: &[Entry], external: &rencord::wasm::External) -> Option<Section> {
    let sections: Vec<Section> = Category::ALL.into_iter().map(Section::Category).chain([Section::External]).collect();
    let mut picked = None;
    for (section, rect) in sections.iter().zip(grid(ui, sections.len(), BOX_H)) {
        let (total, enabled) = match section {
            Section::Category(c) => {
                let mine = entries.iter().filter(|e| e.meta.category == *c);
                (mine.clone().count(), mine.filter(|e| e.enabled).count())
            }
            Section::External => (external.entries().len(), external.entries().iter().filter(|e| e.enabled()).count()),
        };
        if section_box(ui, t, rect, *section, total, enabled) {
            picked = Some(*section);
        }
    }
    picked
}

/// A category's box: its icon, name, what's in it and how many are on.
fn section_box(ui: &mut Ui, t: &Theme, rect: Rect, section: Section, total: usize, enabled: usize) -> bool {
    let (name, blurb, glyph) = about(section);
    let id = egui::Id::new(("plugin_section", section));
    let resp = ui.interact(rect, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_with_time(id.with("hover"), resp.hovered(), 0.12);
    let p = ui.painter();
    card(p, t, rect, hover);
    let inner = rect.shrink(16.0);
    let badge = Rect::from_min_size(inner.min, vec2(36.0, 36.0));
    p.rect_filled(badge, 10.0, t.accent.gamma_multiply(0.18));
    p.text(badge.center(), Align2::CENTER_CENTER, glyph, icon_font(18.0), t.accent);
    let x = badge.right() + 12.0;
    let title = fit(ui, LayoutJob::simple(tr(name).to_string(), bold_font(16.0), t.header_primary, inner.right() - x), 1);
    p.galley(pos2(x, badge.center().y - title.size().y / 2.0), title, t.header_primary);
    let what = fit(ui, LayoutJob::simple(tr(blurb).to_string(), FontId::proportional(13.0), t.text_muted, inner.width()), 2);
    p.galley(pos2(inner.left(), badge.bottom() + 10.0), what, t.text_muted);
    // The counts, and an arrow beside them that nudges along under the pointer.
    let count = trf("Plugins: {total} · Enabled: {enabled}", &[("total", &total), ("enabled", &enabled)]);
    let count = fit(ui, LayoutJob::simple(count, FontId::proportional(12.0), t.header_secondary, inner.width() - 24.0), 1);
    let mid = inner.bottom() - count.size().y / 2.0;
    p.galley(pos2(inner.left(), mid - count.size().y / 2.0), count, t.header_secondary);
    let arrow = pos2(inner.right() - 6.0 + 3.0 * hover, mid);
    p.text(arrow, Align2::CENTER_CENTER, icon::CHEVRON_SMALL_RIGHT, icon_font(14.0), if hover > 0.5 { t.interactive_hover } else { t.interactive_normal });
    resp.clicked()
}

/// Above an open category: the way back, its icon and name, what's in it.
fn back_row(ui: &mut Ui, t: &Theme, section: Section) -> bool {
    let (name, blurb, glyph) = about(section);
    let mut back = false;
    ui.horizontal(|ui| {
        back = Button::secondary("Back").icon(icon::ARROW_LEFT).size(Size::Sm).show(ui, t).clicked();
        ui.add_space(8.0);
        ui.label(RichText::new(glyph).font(icon_font(18.0)).color(t.accent));
        ui.label(RichText::new(tr(name)).font(bold_font(18.0)).color(t.header_primary));
    });
    ui.add_space(4.0);
    ui.label(RichText::new(tr(blurb)).color(t.text_muted));
    ui.add_space(12.0);
    back
}

/// Plugins as tiles, three to a row; `with_category` names each one's
/// category (in search results).
#[allow(clippy::too_many_arguments)]
fn tiles(ui: &mut Ui, t: &Theme, search: &plugin_search::PluginSearch, entries: &[Entry], hits: &[Hit], words: &[String], with_category: bool, asked: &mut Asked) {
    for (hit, rect) in hits.iter().zip(grid(ui, hits.len(), TILE_H)) {
        let (i, e) = (hit.index, &entries[hit.index]);
        let (open, toggled) = tile(ui, t, rect, e, hit, words, with_category);
        if open {
            asked.window = Some(e.meta.id);
        }
        if let Some(on) = toggled {
            asked.toggles.push((i, on));
        }
        // Picked from the suggestions: a ring that fades.
        let glow = search.glow(ui.ctx(), e.meta.id);
        if glow > 0.0 {
            ui.painter().rect_stroke(rect.shrink(1.0), 7.0, Stroke::new(2.0_f32, t.accent.gamma_multiply(glow)));
        }
    }
}

/// A plugin's tile: its name and switch, what it does (and the setting the
/// search found), its tags and who made it. Returns whether it was clicked (to
/// open its window) and the switch's new state if it was flipped.
fn tile(ui: &mut Ui, t: &Theme, rect: Rect, e: &Entry, hit: &Hit, words: &[String], with_category: bool) -> (bool, Option<bool>) {
    let id = egui::Id::new(("plugin_tile", e.meta.id));
    let resp = ui.interact(rect, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_with_time(id.with("hover"), resp.hovered(), 0.12);
    let p = ui.painter().clone();
    card(&p, t, rect, hover);
    let inner = rect.shrink(PAD);
    // The switch, top right (over the card, so it takes its own clicks).
    let switch = Rect::from_min_size(pos2(inner.right() - 40.0, inner.top() - 1.0), vec2(40.0, 24.0));
    let mut on = e.enabled;
    let toggled = toggle_switch(&mut ui.new_child(UiBuilder::new().max_rect(switch)), &mut on, t).changed().then_some(on);
    let name = fit(ui, plugin_search::marked(t, e.meta.name, words, true, bold_font(15.0), t.header_primary, switch.left() - 10.0 - inner.left()), 1);
    p.galley(pos2(inner.left(), switch.center().y - name.size().y / 2.0), name, t.header_primary);
    // What it does, or why it stopped; above the bottom line, the setting the
    // search found.
    let found = (hit.place == Place::Setting && !words.is_empty()).then(|| hit.settings.first().and_then(|&s| e.settings.defs().get(s))).flatten();
    let (text, color) = match &e.crashed {
        Some(c) => (c.as_str(), t.danger),
        None => (tr(e.meta.description), t.text_muted),
    };
    let what = fit(ui, plugin_search::marked(t, text, words, false, FontId::proportional(13.0), color, inner.width()), if found.is_some() { 2 } else { 3 });
    p.galley(pos2(inner.left(), inner.top() + 32.0), what, color);
    let mid = inner.bottom() - 8.0;
    if let Some(def) = found {
        let line = trf("Setting: {name}", &[("name", &tr(def.label))]);
        let g = fit(ui, plugin_search::marked(t, &line, words, false, FontId::proportional(12.0), t.header_secondary, inner.width()), 1);
        p.galley(pos2(inner.left(), mid - 21.0 - g.size().y / 2.0), g, t.header_secondary);
    }
    // The bottom line: tags, then who made it.
    let mut x = inner.left();
    if e.meta.vencord_equivalent.is_some() {
        x = chip(ui, &p, x, mid, tr(" Vencord port ").trim(), t.accent, Color32::WHITE) + 6.0;
    }
    if with_category {
        x = chip(ui, &p, x, mid, tr(about(Section::Category(e.meta.category)).0), overlay(0.12), t.header_secondary) + 6.0;
    }
    let mut right = inner.right();
    if !e.settings.defs().is_empty() {
        p.text(pos2(right - 7.0, mid), Align2::CENTER_CENTER, icon::SETTINGS, icon_font(14.0), if hover > 0.5 { t.interactive_hover } else { t.interactive_normal });
        right -= 22.0;
    }
    let line = trf("by {authors}", &[("authors", &e.meta.authors.join(" & "))]);
    if right - x > 30.0 {
        let g = fit(ui, plugin_search::marked(t, &line, words, false, FontId::proportional(12.0), t.text_muted, right - x), 1);
        p.galley(pos2(x, mid - g.size().y / 2.0), g, t.text_muted);
    }
    (resp.clicked(), toggled)
}

/// A small tag at `x`, centred on `mid`. Returns its right edge.
fn chip(ui: &Ui, p: &Painter, x: f32, mid: f32, text: &str, fill: Color32, color: Color32) -> f32 {
    let g = ui.fonts(|f| f.layout_no_wrap(text.to_string(), bold_font(11.0), color));
    let r = Rect::from_min_size(pos2(x, mid - 8.0), vec2(g.size().x + 10.0, 16.0));
    p.rect_filled(r, 4.0, fill);
    p.galley(pos2(r.left() + 5.0, r.center().y - g.size().y / 2.0), g, color);
    r.right()
}

/// A plugin's window: what it does, who made it, its switch and its
/// settings. Returns true when it's closed.
fn plugin_window(ctx: &egui::Context, t: &Theme, i: usize, e: &Entry, words: &[String], asked: &mut Asked) -> bool {
    // The settings take up to this much of the window's height, scrolling past
    // it. (Asked for outright: the window keeps the size of its first, sizing
    // frame, which would cut the list short.)
    let tall = (ctx.screen_rect().height() * 0.6).max(160.0);
    let closed = super::guild_menu::dialog(ctx, t, e.meta.name, Some(e.meta.description), WINDOW_W, |ui| {
        ui.horizontal(|ui| {
            let by = trf("by {authors}", &[("authors", &e.meta.authors.join(" & "))]);
            ui.label(RichText::new(by).size(12.5).color(t.text_muted));
            if e.meta.vencord_equivalent.is_some() {
                ui.label(RichText::new(tr(" Vencord port ")).size(10.5).strong().color(Color32::WHITE).background_color(t.accent));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut on = e.enabled;
                if toggle_switch(ui, &mut on, t).changed() {
                    asked.toggles.push((i, on));
                }
            });
        });
        if let Some(c) = &e.crashed {
            ui.add_space(6.0);
            ui.colored_label(t.danger, c);
        }
        ui.add_space(16.0);
        let defs = e.settings.defs();
        if defs.is_empty() {
            ui.label(RichText::new(tr("This plugin has no settings.")).color(t.text_muted));
            return;
        }
        ui.label(RichText::new(tr("Settings")).font(bold_font(14.0)).color(t.header_secondary));
        ui.add_space(8.0);
        crate::ui::scroll::vertical().id_salt(("plugin_window", e.meta.id)).max_height(tall).min_scrolled_height(tall).auto_shrink([false, true]).show(ui, |ui| {
            for def in defs {
                if let Some(v) = setting_widget(ui, t, i, def, e.settings.get(def.key), words) {
                    asked.changes.push((i, def.key, v));
                }
            }
        });
    });
    // The dim goes over the settings window the plugin was opened from.
    let layer = |id: &str| egui::LayerId::new(egui::Order::Foreground, egui::Id::new(id));
    ctx.set_sublayer(layer("settings_window"), layer("guild_dialog_dim"));
    closed
}

/// The plugins from files: each one's switch, and the warning to confirm
/// before one runs.
fn external_plugins(ui: &mut Ui, t: &Theme, plugins: &mut rencord::wasm::External) {
    let mut scan = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        scan = Button::secondary("Reload").size(Size::Sm).show(ui, t).clicked();
        if Button::secondary("Open Plugins Folder").size(Size::Sm).show(ui, t).clicked() {
            if let Some(dir) = crate::paths::config_dir().map(|d| d.join("plugins")) {
                let _ = std::fs::create_dir_all(&dir);
                open_folder(&dir);
            }
        }
    });
    // DivineCord: read the folder again when the window comes back into focus
    // (a plugin was just put there), like the themes page does.
    let focused = ui.input(|i| i.focused);
    let focus_id = egui::Id::new("dc_plugins_focus");
    let was_focused = ui.data(|d| d.get_temp::<bool>(focus_id)).unwrap_or(true);
    ui.data_mut(|d| d.insert_temp(focus_id, focused));
    scan |= focused && !was_focused;
    if scan {
        if let Some(dir) = crate::paths::config_dir() {
            plugins.reload(&dir.join("plugins"));
        }
    }
    ui.add_space(8.0);
    // (A folder without both files isn't listed, so say what one holds.)
    note(ui, t, "A plugin is a folder with two files: manifest.json and plugin.wasm (a WebAssembly module).");
    if plugins.entries().is_empty() {
        note(ui, t, "Put a plugin's folder in DivineCord's plugins folder, then press Reload.");
        return;
    }
    for index in 0..plugins.entries().len() {
        let entry = &plugins.entries()[index];
        let mut enable = false;
        let mut disable = false;
        ui.push_id(&entry.id, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&entry.id).color(t.text_normal));
                if entry.enabled() {
                    disable = Button::secondary("Disable").size(Size::Sm).show(ui, t).clicked();
                } else if !entry.pending {
                    enable = Button::secondary("Enable").size(Size::Sm).show(ui, t).clicked();
                }
                if entry.failed {
                    ui.label(RichText::new(tr("Plugin disabled after an error.")).color(t.danger));
                }
            });
            if let Some(hash) = &entry.hash {
                ui.add(egui::Label::new(RichText::new(hash.as_str()).monospace().size(12.0).color(t.text_muted)).wrap().selectable(true));
            }
            if entry.pending {
                ui.label(RichText::new(tr("This plugin can read and change messages you send or edit, including private messages. Only enable plugins you trust.")).color(t.danger));
                ui.horizontal_wrapped(|ui| {
                    disable = Button::secondary("Cancel").size(Size::Sm).show(ui, t).clicked();
                    enable = Button::critical("Confirm").size(Size::Sm).show(ui, t).clicked();
                });
            }
        });
        if disable {
            plugins.disable(index);
        } else if enable {
            plugins.enable(index);
        }
        ui.add_space(8.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_hold_three_at_most_and_fewer_when_narrow() {
        assert_eq!(columns(900.0), 3);
        assert_eq!(columns(3.0 * MIN_W + 2.0 * GAP), 3);
        assert_eq!(columns(3.0 * MIN_W + 2.0 * GAP - 1.0), 2);
        assert_eq!(columns(2.0 * MIN_W + GAP - 1.0), 1);
        assert_eq!(columns(50.0), 1);
    }

    #[test]
    fn every_category_has_its_own_name_and_icon() {
        let sections: Vec<Section> = Category::ALL.into_iter().map(Section::Category).chain([Section::External]).collect();
        let names: std::collections::HashSet<_> = sections.iter().map(|s| about(*s).0).collect();
        let icons: std::collections::HashSet<_> = sections.iter().map(|s| about(*s).2).collect();
        assert_eq!(names.len(), sections.len());
        assert_eq!(icons.len(), sections.len());
    }
}


/// DivineCord: where the server list sits (Left, Top, Right or Bottom).
fn rail_side_row(ui: &mut Ui, t: &Theme) {
    note(ui, t, "Server list position");
    let now = super::ui_theme::side() as usize;
    let pick = pill_row(ui, t, egui::Id::new("dc_rail_pills"), &["Left", "Top", "Right", "Bottom"], now);
    if pick != now {
        super::ui_theme::set_rail_side(pick as u8);
        ui.ctx().request_repaint();
    }
    ui.add_space(8.0);
}


fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// DivineCord: one rounded "bubble" button. Calm when idle, fills with the
/// accent when chosen (the colour eases in), a little brighter under the mouse.
pub fn pill(ui: &mut Ui, t: &Theme, id: egui::Id, label: &str, chosen: bool) -> bool {
    let font = crate::style::medium(13.5);
    let text = crate::i18n::tr(label).to_string();
    let w = ui.painter().layout_no_wrap(text.clone(), font.clone(), Color32::WHITE).size().x + 28.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let on = ui.ctx().animate_bool_with_time(id.with("on"), chosen, 0.18);
    let hot = ui.ctx().animate_bool_with_time(id.with("hot"), resp.hovered(), 0.12);
    let round = rect.height() / 2.0;
    let idle = t.bg_hover.gamma_multiply(0.30 + 0.35 * hot);
    ui.painter().rect_filled(rect, round, mix(idle, t.accent, on));
    if on < 1.0 {
        ui.painter().rect_stroke(rect, round, Stroke::new(1.0_f32, t.border_subtle.gamma_multiply(1.0 - on)));
    }
    let light = 0.299 * t.accent.r() as f32 + 0.587 * t.accent.g() as f32 + 0.114 * t.accent.b() as f32 > 150.0;
    let ink = mix(t.interactive_normal, if light { Color32::BLACK } else { Color32::WHITE }, on.max(hot * 0.6));
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, ink);
    resp.clicked()
}

/// A row of bubbles; returns the chosen one.
pub fn pill_row(ui: &mut Ui, t: &Theme, id: egui::Id, labels: &[&str], mut chosen: usize) -> usize {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (i, label) in labels.iter().enumerate() {
            if pill(ui, t, id.with(i), label, chosen == i) {
                chosen = i;
            }
        }
    });
    chosen
}

/// A row of bubbles in the middle of the available width; returns the chosen one.
pub fn pill_row_centered(ui: &mut Ui, t: &Theme, id: egui::Id, labels: &[&str], mut chosen: usize) -> usize {
    let font = crate::style::medium(13.5);
    let gap = 6.0;
    let widths: f32 = labels.iter().map(|l| ui.painter().layout_no_wrap(crate::i18n::tr(l).to_string(), font.clone(), Color32::WHITE).size().x + 28.0).sum::<f32>()
        + gap * labels.len().saturating_sub(1) as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space(((ui.available_width() - widths) / 2.0).max(0.0));
        for (i, label) in labels.iter().enumerate() {
            if pill(ui, t, id.with(i), label, chosen == i) {
                chosen = i;
            }
        }
    });
    chosen
}

/// DivineCord: the Fonts section, a language tab and its fonts.
pub fn fonts_tab(ui: &mut Ui, t: &Theme) {
    heading(ui, t, "Fonts");
    let id = egui::Id::new("dc_font_lang");
    let mut lang = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0).min(2);
    let langs = ["English", "Arabic", "Other languages"];
    if let Some(i) = clean_dropdown(ui, t, id.with("menu"), langs[lang], &langs) {
        lang = i;
    }
    ui.data_mut(|d| d.insert_temp(id, lang));
    ui.add_space(10.0);
    if lang == 0 {
        fonts_page(ui, t);
    } else {
        note(ui, t, "No fonts here yet. The English fonts are under English.");
    }
}

/// DivineCord: pick the font for all text.
fn fonts_page(ui: &mut Ui, t: &Theme) {
    note(ui, t, "Pick a font for DivineCord's text. Arabic keeps using a font that can draw it.");
    ui.add_space(8.0);
    let now = crate::bundled_fonts::chosen_index();
    let mut pick: Option<Option<usize>> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        if pill(ui, t, egui::Id::new("dc_font_default"), "Default", now.is_none()) {
            pick = Some(None);
        }
        for (i, (name, _)) in crate::bundled_fonts::FONTS.iter().enumerate() {
            if pill(ui, t, egui::Id::new(("dc_font", i)), name, now == Some(i)) {
                pick = Some(Some(i));
            }
        }
    });
    if let Some(p) = pick {
        crate::bundled_fonts::set_chosen(p);
        crate::style::install_fonts(ui.ctx());
    }
}

/// DivineCord: the Updates section, every version's notes, newest first.
pub fn updates_tab(ui: &mut Ui, t: &Theme) {
    heading(ui, t, "Updates");
    type Notes = &'static [(&'static str, &'static str)];
    const RELEASES: [(&str, &str, Notes); 8] = [
        ("0.9.0", "Latest", &[
            ("Automatic updates", "DivineCord checks GitHub for new versions and installs signed updates by itself."),
            ("Read All", "Back in the server list as two check marks: white with nothing to read, purple with mentions, blue for 3 seconds after you press it."),
            ("QuickMention and QuickDelete", "Buttons on messages: mention the author, or delete your own message at once."),
            ("Mark as UnGhosted", "Right-click a DM to clear its ghost until they write again."),
            ("Watching a stream", "An X stops watching, an eye hides the stream's quality, the share button opens Share Your Screen, and full screen has the call controls and volume."),
            ("Arabic", "العربية is in the language list, with a bundled Arabic font and right-to-left text. Most of the interface is still English."),
            ("Sharper icons", "The app, taskbar and Home icons are drawn as vectors."),
            ("42 more themes", "12 new wallpapers and 30 new colour themes."),
            ("Typing word box", "A bigger text box and a better Use button."),
        ]),
        ("0.8.2", "", &[
            ("Ghost colours that stay visible", "On a white theme the white ghost turns blue, on a black theme the black one turns orange, so a ghost never blends into its row."),
        ]),
        ("0.8.1", "", &[
            ("Messages and logins work again", "Discord started refusing this app's HTTP/2 requests (403 internal network error). It now talks HTTP/1.1, and the Discord build number is current."),
            ("Ghosted", "A ghost in a DM whose last message waits for your reply: white after an hour, red after a day, purple after a week, black after a month."),
            ("HoldYourTongue", "Stops a message with words you chose to hold back from being sent."),
            ("Typing Indicator", "Its own section in Settings, like Fonts and Themes."),
            ("About", "The Join button has its own colour on any theme, and the Support pill has its own row."),
        ]),
        ("0.7.5", "", &[
            ("105 wallpapers", "Every wallpaper has its name and is softened, so it is easy on the eyes."),
            ("Random pick", "Pick a random color theme or wallpaper with one button."),
            ("Check for Updates", "Next to Log Out. DivineCord also looks by itself when it starts."),
            ("Copy Account Token", "Next to Log Out, behind a second click and a warning."),
            ("Locked voice channels", "A voice channel you can't join shows a lock and no longer hangs on Connecting."),
            ("Stream viewers", "An eye mark in the voice list shows who is watching a stream."),
            ("Role icons", "Hover a role icon to see the role's name."),
            ("Mouse side buttons", "Back and forward, like Discord."),
            ("Screen mirroring", "Your own screen share is no longer drawn back onto itself.")        ,
            ("Fixes", "The members under a shared screen are no longer cut off, the Home button has no blue, and DivineCord replaces Rencord in the menus."),
            ("Typing Indicator", "Its own section, with a cleaner, bigger dropdown."),
            ("6 more plugins", "UwUify, Vaporwave, MockingCase, LeetSpeak, SpaceOut and Clap."),
        ]),
        ("0.6.0", "", &[
            ("Typing word", "Pick what \"is typing…\" says on your screen: yapping, larping, cooking or your own word. Only you see it."),
            ("Fonts language menu", "The language switch in Fonts is a dropdown now."),
        ]),
        ("0.5.9", "", &[
            ("Resizable call", "Drag the bar along the bottom of a DM call to make it taller or shorter. It starts bigger now."),
            ("Room for your name", "The profile panel is wider with the server list on the top or bottom."),
            ("Friend request dates", "A request shows how many days ago it arrived or was sent."),
            ("New Updates section", "Every version's notes in one place, newest first."),
            ("12 more wallpapers", "Nagi, Juuzou Suzuya, Goku, Vegeta, Kaneki, Gojo and more, under Themes, Backgrounds."),
            ("Support DivineCord", "One button, two sides: Ko-fi and SociaBuzz."),
            ("Bigger icons", "The Home button's icon fills its tile and the app icon is larger."),
            ("More commands", "/choose, /rolldice, /flipcoin, /ask, /randomnumber and /gettime, from Equicord's MoreCommands."),
        ]),
        ("0.5.8", "", &[
            ("Bubble DM filter", "All, Friends and Groups in calmer, cleaner bubbles."),
            ("Read All on Home", "Right-click the Home button to mark everything as read."),
            ("140 fonts", "Their own Fonts section, and names follow the font you pick."),
            ("24 wallpaper themes", "Your wallpapers, under Themes, Backgrounds."),
            ("6 new plugins", "WriteUpperCase, TalkInReverse, Signature, NormalizeMessageLinks, PolishWording and GoogleThat."),
        ]),
        ("0.5.6", "", &[
            ("Server list position", "Left, Top, Right or Bottom."),
            ("Themes sections", "Colors, Backgrounds and Custom."),
            ("New look", "The DivineCord name, icon, credits and setup window."),
        ]),
    ];
    for (version, tag, notes) in RELEASES {
        let latest = !tag.is_empty();
        egui::Frame::none().fill(t.bg_secondary).rounding(14.0).inner_margin(16.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let label = format!("v{version}");
                let galley = ui.painter().layout_no_wrap(label.clone(), crate::style::medium(13.0), Color32::WHITE);
                let (r, _) = ui.allocate_exact_size(vec2(galley.size().x + 22.0, 26.0), Sense::hover());
                ui.painter().rect_filled(r, 13.0, if latest { t.accent } else { t.bg_hover });
                let light = 0.299 * t.accent.r() as f32 + 0.587 * t.accent.g() as f32 + 0.114 * t.accent.b() as f32 > 150.0;
                let ink = if latest && light { Color32::BLACK } else { Color32::WHITE };
                ui.painter().text(r.center(), Align2::CENTER_CENTER, label, crate::style::medium(13.0), ink);
                if latest {
                    ui.label(RichText::new("Latest").size(13.0).color(t.accent));
                }
            });
            ui.add_space(10.0);
            for (title, body) in notes {
                ui.horizontal_top(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(10.0, 18.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, t.accent);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(*title).strong().color(t.header_primary));
                        ui.label(RichText::new(*body).color(t.text_muted));
                    });
                });
                ui.add_space(6.0);
            }
        });
        ui.add_space(12.0);
    }
    note(ui, t, "Created by DivineLegendary. DivineCord is based on RustCord by VRonGitHub.");
}


/// DivineCord: a wide, rounded dropdown like Discord's own: big text, a chevron on the right.
/// Returns the position of the option picked this frame.
pub fn clean_dropdown(ui: &mut Ui, t: &Theme, id: egui::Id, current: &str, options: &[&str]) -> Option<usize> {
    let mut picked = None;
    let width = ui.available_width().min(520.0);
    ui.scope(|ui| {
        {
            let spacing = ui.spacing_mut();
            spacing.interact_size.y = 44.0;
            spacing.button_padding = vec2(16.0, 12.0);
        }
        let v = ui.visuals_mut();
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.rounding = egui::Rounding::same(10.0);
            w.fg_stroke.color = t.header_primary;
        }
        v.widgets.inactive.weak_bg_fill = t.bg_secondary;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, t.border_subtle);
        v.widgets.hovered.weak_bg_fill = t.bg_hover;
        v.widgets.open.weak_bg_fill = t.bg_hover;
        egui::ComboBox::new(id, "")
            .width(width)
            .selected_text(RichText::new(current).size(15.0).strong().color(t.header_primary))
            .show_ui(ui, |ui| {
                ui.spacing_mut().button_padding = vec2(12.0, 9.0);
                for (i, option) in options.iter().enumerate() {
                    if ui.selectable_label(*option == current, RichText::new(*option).size(15.0)).clicked() {
                        picked = Some(i);
                    }
                }
            });
    });
    picked
}

/// DivineCord: the Typing Indicator section: the word "is typing…" uses on YOUR screen.
fn typing_word_row(ui: &mut Ui, t: &Theme) {
    ui.add_space(6.0);
    egui::Frame::none().fill(t.bg_secondary).rounding(12.0).inner_margin(16.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("Typing Indicator").size(17.0).strong().color(t.header_primary));
        note(ui, t, "How \"is typing…\" reads on your screen. Only you see it; other people's apps still say typing.");
        ui.add_space(6.0);
        const PRESETS: [&str; 10] = ["typing", "yapping", "larping", "cooking", "vibing", "plotting", "scheming", "ranting", "manifesting", "writing a novel"];
        let current = crate::typing_word::custom().unwrap_or_else(|| "typing".to_string());
        if let Some(i) = clean_dropdown(ui, t, egui::Id::new("dc_typing_word"), &current, &PRESETS) {
            crate::typing_word::set(PRESETS[i]);
        }
        ui.add_space(8.0);
        let id = egui::Id::new("dc_typing_custom");
        let mut custom: String = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let width = (ui.available_width() - 84.0 - 10.0).max(160.0);
            let edit = ui.add_sized(
                vec2(width, 42.0),
                egui::TextEdit::singleline(&mut custom).hint_text(RichText::new("Or write your own…").size(15.0)).margin(egui::Margin::symmetric(14.0, 12.0)),
            );
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let ready = !custom.trim().is_empty();
            if (use_button(ui, t, "Use", ready) || (enter && ready)) && ready {
                crate::typing_word::set(&custom);
            }
        });
        ui.data_mut(|d| d.insert_temp(id, custom));
    });
    ui.add_space(10.0);
}


/// DivineCord: the Typing Indicator section.
pub fn typing_tab(ui: &mut Ui, t: &Theme) {
    heading(ui, t, "Typing Indicator");
    typing_word_row(ui, t);
}


/// A big accent button for a text box ("Use"); greyed out until there is something to use.
fn use_button(ui: &mut Ui, t: &Theme, label: &str, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(84.0, 42.0), if enabled { Sense::click() } else { Sense::hover() });
    let resp = if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp };
    let hot = ui.ctx().animate_bool_with_time(resp.id.with("hot"), enabled && resp.hovered(), 0.12);
    let base = if enabled { t.accent } else { t.bg_hover };
    ui.painter().rect_filled(rect, 10.0, mix(base, Color32::WHITE, 0.14 * hot));
    let light = 0.299 * t.accent.r() as f32 + 0.587 * t.accent.g() as f32 + 0.114 * t.accent.b() as f32 > 150.0;
    let ink = if !enabled { t.text_muted } else if light { Color32::BLACK } else { Color32::WHITE };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, crate::style::medium(15.0), ink);
    enabled && resp.clicked()
}
