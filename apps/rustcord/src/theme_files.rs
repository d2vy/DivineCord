// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! Settings → Themes' folder, like Vencord's: the theme files (.css) in it
//! are listed there, and one of them can be switched on. A file picked with
//! "Add a Theme File…" or dropped onto the page is copied in.

use std::io::Read;
use std::path::{Path, PathBuf};

/// A theme file in the folder.
#[derive(Clone, Debug)]
pub struct LocalTheme {
    pub path: PathBuf,
    /// Its file name, as shown when the theme names itself nothing.
    pub file: String,
    pub meta: rencord::theme::Meta,
}

impl LocalTheme {
    /// The theme's own name, else its file name without `.css`
    /// (BetterDiscord's are named `X.theme.css`).
    pub fn name(&self) -> &str {
        match &self.meta.name {
            Some(name) => name,
            None => self.file.strip_suffix(".css").map(|f| f.strip_suffix(".theme").unwrap_or(f)).unwrap_or(&self.file),
        }
    }
}

/// The most files listed: a folder of thousands isn't a themes folder.
const MAX_LISTED: usize = 200;
/// A theme file over this size isn't one (the same limit as a theme's link).
pub const MAX_BYTES: u64 = 2 * 1024 * 1024;
/// How much of each file is read for its header.
const HEADER_BYTES: u64 = 8192;

/// `themes` in DivineCord's config folder.
const BUILTIN: &[(&str, &str)] = &[
    ("nagi.css", include_str!("../themes/nagi.css")),
    ("lucia.css", include_str!("../themes/lucia.css")),
    ("zhoufan.css", include_str!("../themes/zhoufan.css")),
    ("goku-ultra-instinct.css", include_str!("../themes/goku.css")),
    ("vegeta.css", include_str!("../themes/vegeta.css")),
    ("juuzou-suzuya.css", include_str!("../themes/juzo.css")),
    ("arima.css", include_str!("../themes/arima.css")),
    ("kaneki.css", include_str!("../themes/kaneki.css")),
    ("gojo.css", include_str!("../themes/gojo.css")),
    ("itachi.css", include_str!("../themes/itachi.css")),
    ("zero-two.css", include_str!("../themes/zerotwo.css")),
    ("catppuccin-mocha.css", include_str!("../themes/catppuccin-mocha.css")),
    ("dracula.css", include_str!("../themes/dracula.css")),
    ("nord.css", include_str!("../themes/nord.css")),
    ("gruvbox.css", include_str!("../themes/gruvbox.css")),
    ("tokyo-night.css", include_str!("../themes/tokyo-night.css")),
    ("rose-pine.css", include_str!("../themes/rose-pine.css")),
    ("solarized-dark.css", include_str!("../themes/solarized-dark.css")),
    ("one-dark.css", include_str!("../themes/one-dark.css")),
    ("monokai.css", include_str!("../themes/monokai.css")),
    ("synthwave.css", include_str!("../themes/synthwave.css")),
    ("cyberpunk.css", include_str!("../themes/cyberpunk.css")),
    ("material-ocean.css", include_str!("../themes/material-ocean.css")),
    ("night-owl.css", include_str!("../themes/night-owl.css")),
    ("kanagawa.css", include_str!("../themes/kanagawa.css")),
    ("everforest.css", include_str!("../themes/everforest.css")),
    ("amoled-black.css", include_str!("../themes/amoled-black.css")),
    ("amoled-pink.css", include_str!("../themes/amoled-pink.css")),
    ("amoled-blue.css", include_str!("../themes/amoled-blue.css")),
    ("sakura.css", include_str!("../themes/sakura.css")),
    ("matcha.css", include_str!("../themes/matcha.css")),
    ("sunset.css", include_str!("../themes/sunset.css")),
    ("aurora.css", include_str!("../themes/aurora.css")),
    ("crimson.css", include_str!("../themes/crimson.css")),
    ("emerald.css", include_str!("../themes/emerald.css")),
    ("tanjiro.css", include_str!("../themes/tanjiro.css")),
    ("nezuko.css", include_str!("../themes/nezuko.css")),
    ("zenitsu.css", include_str!("../themes/zenitsu.css")),
    ("rengoku.css", include_str!("../themes/rengoku.css")),
    ("sasuke.css", include_str!("../themes/sasuke.css")),
    ("naruto.css", include_str!("../themes/naruto.css")),
    ("luffy.css", include_str!("../themes/luffy.css")),
    ("zoro.css", include_str!("../themes/zoro.css")),
    ("levi.css", include_str!("../themes/levi.css")),
    ("mikasa.css", include_str!("../themes/mikasa.css")),
    ("l-lawliet.css", include_str!("../themes/l-lawliet.css")),
    ("giyu.css", include_str!("../themes/giyu.css")),
    ("shinobu.css", include_str!("../themes/shinobu.css")),
    ("rem.css", include_str!("../themes/rem.css")),
    ("ram.css", include_str!("../themes/ram.css")),
    ("killua.css", include_str!("../themes/killua.css")),
    ("gon.css", include_str!("../themes/gon.css")),
    ("sukuna.css", include_str!("../themes/sukuna.css")),
    ("lelouch.css", include_str!("../themes/lelouch.css")),
    ("eren.css", include_str!("../themes/eren.css")),
    ("megumi.css", include_str!("../themes/megumi.css")),
    ("hisoka.css", include_str!("../themes/hisoka.css")),
    ("asuna.css", include_str!("../themes/asuna.css")),
    ("rimuru.css", include_str!("../themes/rimuru.css")),
    ("denji.css", include_str!("../themes/denji.css")),
    ("power.css", include_str!("../themes/power.css")),
    ("yuji.css", include_str!("../themes/yuji.css")),
    ("nobara.css", include_str!("../themes/nobara.css")),
    ("frieren.css", include_str!("../themes/frieren.css")),
    ("anya.css", include_str!("../themes/anya.css")),
    ("yor.css", include_str!("../themes/yor.css")),
    ("bocchi.css", include_str!("../themes/bocchi.css")),
    ("marin.css", include_str!("../themes/marin.css")),
    ("muzan.css", include_str!("../themes/muzan.css")),
    ("akaza.css", include_str!("../themes/akaza.css")),
    ("madara.css", include_str!("../themes/madara.css")),
    ("minato.css", include_str!("../themes/minato.css")),
    ("hinata.css", include_str!("../themes/hinata.css")),
    ("kakashi.css", include_str!("../themes/kakashi.css")),
    ("asta.css", include_str!("../themes/asta.css")),
    ("yami.css", include_str!("../themes/yami.css")),
    ("ocean-deep.css", include_str!("../themes/ocean-deep.css")),
    ("mint-choc.css", include_str!("../themes/mint-choc.css")),
    ("lavender-haze.css", include_str!("../themes/lavender-haze.css")),
    ("blood-moon.css", include_str!("../themes/blood-moon.css")),
    ("neon-tokyo.css", include_str!("../themes/neon-tokyo.css")),
    ("terminal-green.css", include_str!("../themes/terminal-green.css")),
    ("vaporwave.css", include_str!("../themes/vaporwave.css")),
    ("coffee.css", include_str!("../themes/coffee.css")),
    ("gold-black.css", include_str!("../themes/gold-black.css")),
    ("marin-kitagawa.css", include_str!("../themes/marin-kitagawa.css")),
    ("catppuccin-macchiato.css", include_str!("../themes/catppuccin-macchiato.css")),
    ("catppuccin-frappe.css", include_str!("../themes/catppuccin-frappe.css")),
    ("github-dark.css", include_str!("../themes/github-dark.css")),
    ("vscode-dark.css", include_str!("../themes/vscode-dark.css")),
    ("palenight.css", include_str!("../themes/palenight.css")),
    ("ayu-mirage.css", include_str!("../themes/ayu-mirage.css")),
    ("ayu-dark.css", include_str!("../themes/ayu-dark.css")),
    ("horizon.css", include_str!("../themes/horizon.css")),
    ("shades-of-purple.css", include_str!("../themes/shades-of-purple.css")),
    ("cobalt.css", include_str!("../themes/cobalt.css")),
    ("tomorrow-night.css", include_str!("../themes/tomorrow-night.css")),
    ("oceanic-next.css", include_str!("../themes/oceanic-next.css")),
    ("spacegray.css", include_str!("../themes/spacegray.css")),
    ("iceberg.css", include_str!("../themes/iceberg.css")),
    ("snazzy.css", include_str!("../themes/snazzy.css")),
    ("mellow-pink.css", include_str!("../themes/mellow-pink.css")),
    ("peach.css", include_str!("../themes/peach.css")),
    ("lime.css", include_str!("../themes/lime.css")),
    ("teal-wave.css", include_str!("../themes/teal-wave.css")),
    ("violet-night.css", include_str!("../themes/violet-night.css")),
    ("rose-gold.css", include_str!("../themes/rose-gold.css")),
    ("steel-blue.css", include_str!("../themes/steel-blue.css")),
    ("ember.css", include_str!("../themes/ember.css")),
    ("sand.css", include_str!("../themes/sand.css")),
    ("midnight-green.css", include_str!("../themes/midnight-green.css")),
    ("cherry-blossom-night.css", include_str!("../themes/cherry-blossom-night.css")),
    ("storm.css", include_str!("../themes/storm.css")),
    ("graphite.css", include_str!("../themes/graphite.css")),
    ("bg-ai-hoshino-oshi-no-ko.css", include_str!("../themes/bg-ai-hoshino-oshi-no-ko.css")),
    ("bg-ai-hoshino-oshi-no.css", include_str!("../themes/bg-ai-hoshino-oshi-no.css")),
    ("bg-anime-girl.css", include_str!("../themes/bg-anime-girl.css")),
    ("bg-arcane-purple.css", include_str!("../themes/bg-arcane-purple.css")),
    ("bg-attack-on-titan.css", include_str!("../themes/bg-attack-on-titan.css")),
    ("bg-black-asta-black.css", include_str!("../themes/bg-black-asta-black.css")),
    ("bg-black-clover-asta.css", include_str!("../themes/bg-black-clover-asta.css")),
    ("bg-black-clover-devil.css", include_str!("../themes/bg-black-clover-devil.css")),
    ("bg-bleach-thousand.css", include_str!("../themes/bg-bleach-thousand.css")),
    ("bg-bleach-thousand-2.css", include_str!("../themes/bg-bleach-thousand-2.css")),
    ("bg-bleach-thousand-3.css", include_str!("../themes/bg-bleach-thousand-3.css")),
    ("bg-blue-exorcist.css", include_str!("../themes/bg-blue-exorcist.css")),
    ("bg-blue-lock-season.css", include_str!("../themes/bg-blue-lock-season.css")),
    ("bg-blue-lock-season-2.css", include_str!("../themes/bg-blue-lock-season-2.css")),
    ("bg-bungo-stray-dogs.css", include_str!("../themes/bg-bungo-stray-dogs.css")),
    ("bg-castorice-honkai.css", include_str!("../themes/bg-castorice-honkai.css")),
    ("bg-chainsaw-man.css", include_str!("../themes/bg-chainsaw-man.css")),
    ("bg-cheng-xiaoshi-lu.css", include_str!("../themes/bg-cheng-xiaoshi-lu.css")),
    ("bg-chika-fujiwara.css", include_str!("../themes/bg-chika-fujiwara.css")),
    ("bg-choso-red-aesthetic.css", include_str!("../themes/bg-choso-red-aesthetic.css")),
    ("bg-dandadan-the-movie.css", include_str!("../themes/bg-dandadan-the-movie.css")),
    ("bg-dark-moon-the-blood.css", include_str!("../themes/bg-dark-moon-the-blood.css")),
    ("bg-demon-slayer.css", include_str!("../themes/bg-demon-slayer.css")),
    ("bg-devil-anime-girl.css", include_str!("../themes/bg-devil-anime-girl.css")),
    ("bg-devil-may-cry.css", include_str!("../themes/bg-devil-may-cry.css")),
    ("bg-dragon-ball-daima.css", include_str!("../themes/bg-dragon-ball-daima.css")),
    ("bg-dragon-ball-super.css", include_str!("../themes/bg-dragon-ball-super.css")),
    ("bg-dragon-ball-super-2.css", include_str!("../themes/bg-dragon-ball-super-2.css")),
    ("bg-dragon-ball-super-3.css", include_str!("../themes/bg-dragon-ball-super-3.css")),
    ("bg-frieren-frieren.css", include_str!("../themes/bg-frieren-frieren.css")),
    ("bg-gabimaru-hells.css", include_str!("../themes/bg-gabimaru-hells.css")),
    ("bg-gachiakuta.css", include_str!("../themes/bg-gachiakuta.css")),
    ("bg-gachiakuta-anime.css", include_str!("../themes/bg-gachiakuta-anime.css")),
    ("bg-gintama-gintoki-sakata.css", include_str!("../themes/bg-gintama-gintoki-sakata.css")),
    ("bg-giyu-tomioka-demon.css", include_str!("../themes/bg-giyu-tomioka-demon.css")),
    ("bg-hatsune-miku.css", include_str!("../themes/bg-hatsune-miku.css")),
    ("bg-honkai-star-rail.css", include_str!("../themes/bg-honkai-star-rail.css")),
    ("bg-hunter-x-hunter.css", include_str!("../themes/bg-hunter-x-hunter.css")),
    ("bg-itachi-uchiha.css", include_str!("../themes/bg-itachi-uchiha.css")),
    ("bg-jinshi-maomao.css", include_str!("../themes/bg-jinshi-maomao.css")),
    ("bg-jujutsu-kaisen-0.css", include_str!("../themes/bg-jujutsu-kaisen-0.css")),
    ("bg-jujutsu-kaisen-0-2.css", include_str!("../themes/bg-jujutsu-kaisen-0-2.css")),
    ("bg-jujutsu-kaisen.css", include_str!("../themes/bg-jujutsu-kaisen.css")),
    ("bg-jujutsu-kaisen-2.css", include_str!("../themes/bg-jujutsu-kaisen-2.css")),
    ("bg-jujutsu-kaisen-3.css", include_str!("../themes/bg-jujutsu-kaisen-3.css")),
    ("bg-kagurabachi-chihiro.css", include_str!("../themes/bg-kagurabachi-chihiro.css")),
    ("bg-kame-house-dragon.css", include_str!("../themes/bg-kame-house-dragon.css")),
    ("bg-kanto-manji-gang.css", include_str!("../themes/bg-kanto-manji-gang.css")),
    ("bg-kazutora-hanemiya.css", include_str!("../themes/bg-kazutora-hanemiya.css")),
    ("bg-kyojuro-rengoku.css", include_str!("../themes/bg-kyojuro-rengoku.css")),
    ("bg-l-lawliet-death.css", include_str!("../themes/bg-l-lawliet-death.css")),
    ("bg-liebe-black-clover.css", include_str!("../themes/bg-liebe-black-clover.css")),
    ("bg-lord-of-mysteries.css", include_str!("../themes/bg-lord-of-mysteries.css")),
    ("bg-lord-of-mysteries-2.css", include_str!("../themes/bg-lord-of-mysteries-2.css")),
    ("bg-lumine-intertwined.css", include_str!("../themes/bg-lumine-intertwined.css")),
    ("bg-makima-chainsaw-man.css", include_str!("../themes/bg-makima-chainsaw-man.css")),
    ("bg-makima-angel-wings.css", include_str!("../themes/bg-makima-angel-wings.css")),
    ("bg-makima-chainsaw-man-minimal-art-amoled-black-background.css", include_str!("../themes/bg-makima-chainsaw-man-minimal-art-amoled-black-background.css")),
    ("bg-makima-devil-chainsaw-man.css", include_str!("../themes/bg-makima-devil-chainsaw-man.css")),
    ("bg-marin-kitagawa-my.css", include_str!("../themes/bg-marin-kitagawa-my.css")),
    ("bg-miyamoto-musashi.css", include_str!("../themes/bg-miyamoto-musashi.css")),
    ("bg-miyamoto-musashi-2.css", include_str!("../themes/bg-miyamoto-musashi-2.css")),
    ("bg-miyamoto-musashi-3.css", include_str!("../themes/bg-miyamoto-musashi-3.css")),
    ("bg-miyamoto-musashi-4.css", include_str!("../themes/bg-miyamoto-musashi-4.css")),
    ("bg-momo-dandadan.css", include_str!("../themes/bg-momo-dandadan.css")),
    ("bg-mushoku-tensei.css", include_str!("../themes/bg-mushoku-tensei.css")),
    ("bg-new-saga-anime.css", include_str!("../themes/bg-new-saga-anime.css")),
    ("bg-one-piece-character.css", include_str!("../themes/bg-one-piece-character.css")),
    ("bg-one-piece-film-god.css", include_str!("../themes/bg-one-piece-film-god.css")),
    ("bg-raiden-shogun.css", include_str!("../themes/bg-raiden-shogun.css")),
    ("bg-rei-ayanami-neon.css", include_str!("../themes/bg-rei-ayanami-neon.css")),
    ("bg-rei-ayanami-neon-2.css", include_str!("../themes/bg-rei-ayanami-neon-2.css")),
    ("bg-rin-okumura-ichigo.css", include_str!("../themes/bg-rin-okumura-ichigo.css")),
    ("bg-rudo-surebrec.css", include_str!("../themes/bg-rudo-surebrec.css")),
    ("bg-ruri-rocks-2025.css", include_str!("../themes/bg-ruri-rocks-2025.css")),
    ("bg-samurai-gintoki.css", include_str!("../themes/bg-samurai-gintoki.css")),
    ("bg-seishiro-nagi-reo.css", include_str!("../themes/bg-seishiro-nagi-reo.css")),
    ("bg-sekiro-no-defeat.css", include_str!("../themes/bg-sekiro-no-defeat.css")),
    ("bg-si-arknights.css", include_str!("../themes/bg-si-arknights.css")),
    ("bg-solo-leveling.css", include_str!("../themes/bg-solo-leveling.css")),
    ("bg-solo-leveling-2.css", include_str!("../themes/bg-solo-leveling-2.css")),
    ("bg-son-goku-dragon.css", include_str!("../themes/bg-son-goku-dragon.css")),
    ("bg-sosuke-aizen-bleach.css", include_str!("../themes/bg-sosuke-aizen-bleach.css")),
    ("bg-steins-gate.css", include_str!("../themes/bg-steins-gate.css")),
    ("bg-steins-gate-anime.css", include_str!("../themes/bg-steins-gate-anime.css")),
    ("bg-steins-gate-black.css", include_str!("../themes/bg-steins-gate-black.css")),
    ("bg-sung-jinwoo-high.css", include_str!("../themes/bg-sung-jinwoo-high.css")),
    ("bg-sung-jinwoo-season.css", include_str!("../themes/bg-sung-jinwoo-season.css")),
    ("bg-sword-art-online.css", include_str!("../themes/bg-sword-art-online.css")),
    ("bg-takanashi-hoshino.css", include_str!("../themes/bg-takanashi-hoshino.css")),
    ("bg-taro-sakamoto.css", include_str!("../themes/bg-taro-sakamoto.css")),
    ("bg-taro-sakamoto-2.css", include_str!("../themes/bg-taro-sakamoto-2.css")),
    ("bg-the-one-piece.css", include_str!("../themes/bg-the-one-piece.css")),
    ("bg-the-rising-of-the.css", include_str!("../themes/bg-the-rising-of-the.css")),
    ("bg-to-be-hero-x-teaser.css", include_str!("../themes/bg-to-be-hero-x-teaser.css")),
    ("bg-wind-breaker.css", include_str!("../themes/bg-wind-breaker.css")),
    ("bg-wuthering-waves.css", include_str!("../themes/bg-wuthering-waves.css")),
    ("bg-yu-the-boxer-poster.css", include_str!("../themes/bg-yu-the-boxer-poster.css")),
    ("bg-yuji-itadori-x-yuta.css", include_str!("../themes/bg-yuji-itadori-x-yuta.css")),
    ("bg-yuta-okkotsu-dark.css", include_str!("../themes/bg-yuta-okkotsu-dark.css")),
    ("bg-zenitsu-agatsuma.css", include_str!("../themes/bg-zenitsu-agatsuma.css")),
    ("bg-zenitsu-agatsuma-2.css", include_str!("../themes/bg-zenitsu-agatsuma-2.css")),
    ("bg-zenitsu-agatsuma-3.css", include_str!("../themes/bg-zenitsu-agatsuma-3.css")),
    ("bg-zenitsu-agatsuma-4.css", include_str!("../themes/bg-zenitsu-agatsuma-4.css")),
    ("bg-zero-two-pink.css", include_str!("../themes/bg-zero-two-pink.css")),
    ("bg-avengers-doomsday-cathedral.css", include_str!("../themes/bg-avengers-doomsday-cathedral.css")),
    ("bg-avengers-doomsday-heroes.css", include_str!("../themes/bg-avengers-doomsday-heroes.css")),
    ("bg-avengers-doomsday-doom.css", include_str!("../themes/bg-avengers-doomsday-doom.css")),
    ("bg-avengers-secret-wars.css", include_str!("../themes/bg-avengers-secret-wars.css")),
    ("bg-captain-america.css", include_str!("../themes/bg-captain-america.css")),
    ("bg-doctor-doom-smoke.css", include_str!("../themes/bg-doctor-doom-smoke.css")),
    ("bg-gambit-and-yelena.css", include_str!("../themes/bg-gambit-and-yelena.css")),
    ("bg-iron-man-infinity.css", include_str!("../themes/bg-iron-man-infinity.css")),
    ("bg-spider-man.css", include_str!("../themes/bg-spider-man.css")),
    ("bg-thor-chris.css", include_str!("../themes/bg-thor-chris.css")),
    ("bg-thor-odinforce.css", include_str!("../themes/bg-thor-odinforce.css")),
    ("bg-doom-throne-room.css", include_str!("../themes/bg-doom-throne-room.css")),
    ("deep-space.css", include_str!("../themes/deep-space.css")),
    ("mocha-latte.css", include_str!("../themes/mocha-latte.css")),
    ("plum-wine.css", include_str!("../themes/plum-wine.css")),
    ("arctic.css", include_str!("../themes/arctic.css")),
    ("jungle.css", include_str!("../themes/jungle.css")),
    ("volcano.css", include_str!("../themes/volcano.css")),
    ("royal-gold.css", include_str!("../themes/royal-gold.css")),
    ("neon-mint.css", include_str!("../themes/neon-mint.css")),
    ("cotton-candy.css", include_str!("../themes/cotton-candy.css")),
    ("sapphire.css", include_str!("../themes/sapphire.css")),
    ("ruby.css", include_str!("../themes/ruby.css")),
    ("amethyst.css", include_str!("../themes/amethyst.css")),
    ("coral-reef.css", include_str!("../themes/coral-reef.css")),
    ("steel.css", include_str!("../themes/steel.css")),
    ("moss.css", include_str!("../themes/moss.css")),
    ("twilight.css", include_str!("../themes/twilight.css")),
    ("ocean-night.css", include_str!("../themes/ocean-night.css")),
    ("blush.css", include_str!("../themes/blush.css")),
    ("autumn.css", include_str!("../themes/autumn.css")),
    ("midnight-blue.css", include_str!("../themes/midnight-blue.css")),
    ("lavender-ink.css", include_str!("../themes/lavender-ink.css")),
    ("mint-ice.css", include_str!("../themes/mint-ice.css")),
    ("crimson-night.css", include_str!("../themes/crimson-night.css")),
    ("solar.css", include_str!("../themes/solar.css")),
    ("slate-rose.css", include_str!("../themes/slate-rose.css")),
    ("teal-gold.css", include_str!("../themes/teal-gold.css")),
    ("inkwell.css", include_str!("../themes/inkwell.css")),
    ("peach-fuzz.css", include_str!("../themes/peach-fuzz.css")),
    ("acid.css", include_str!("../themes/acid.css")),
    ("galaxy-pink.css", include_str!("../themes/galaxy-pink.css")),
];

const OBSOLETE: &[&str] = &["bg-aurora-sky.css", "bg-city-night.css", "bg-desert.css", "bg-forest.css", "bg-gojo.css", "bg-goku-ui.css", "bg-itachi.css", "bg-juuzou.css", "bg-kaneki.css", "bg-levi.css", "bg-lucia.css", "bg-marin-gold.css", "bg-mountain.css", "bg-nagi.css", "bg-nebula.css", "bg-ocean.css", "bg-sakura-sky.css", "bg-vegeta.css", "bg-wallpaper-01.css", "bg-wallpaper-02.css", "bg-wallpaper-03.css", "bg-wallpaper-04.css", "bg-wallpaper-05.css", "bg-wallpaper-06.css", "bg-wallpaper-07.css", "bg-wallpaper-08.css", "bg-wallpaper-09.css", "bg-wallpaper-10.css", "bg-wallpaper-11.css", "bg-wallpaper-12.css", "bg-wallpaper-13.css", "bg-wallpaper-14.css", "bg-wallpaper-15.css", "bg-wallpaper-16.css", "bg-wallpaper-17.css", "bg-wallpaper-18.css", "bg-wallpaper-19.css", "bg-wallpaper-20.css", "bg-wallpaper-21.css", "bg-wallpaper-22.css", "bg-wallpaper-23.css", "bg-wallpaper-24.css", "bg-zero-two.css", "bg-zhou-fan.css"];

/// Whether this theme file is one of DivineCord's own.
pub fn is_builtin(file: &str) -> bool {
    BUILTIN.iter().any(|(name, _)| *name == file)
}

/// DivineCord's own themes, written to the themes folder once (never overwritten).
pub fn seed_builtin() {
    let Ok(dir) = ensure_dir() else { return };
    // (Themes an older DivineCord put there and this one no longer has.)
    for name in OBSOLETE {
        let _ = std::fs::remove_file(dir.join(name));
    }
    let marker = dir.join(".divinecord-seeded-v7");
    if marker.exists() {
        return;
    }
    for (name, css) in BUILTIN {
        let p = dir.join(name);
        if !p.exists() {
            let _ = std::fs::write(p, css);
        }
    }
    let _ = std::fs::write(marker, "1");
}

pub fn dir() -> Option<PathBuf> {
    crate::paths::config_dir().map(|d| d.join("themes"))
}

/// The folder, made if it isn't there yet.
pub fn ensure_dir() -> std::io::Result<PathBuf> {
    let dir = dir().ok_or_else(|| std::io::Error::other("DivineCord has no config folder"))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Whether `path` names a .css file.
pub fn is_css(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("css"))
}

/// The theme files in the folder, by name. Reads only each file's first few
/// KB (for its `@name`, `@author`, …).
pub fn list() -> Vec<LocalTheme> {
    let Some(entries) = dir().and_then(|d| std::fs::read_dir(d).ok()) else { return Vec::new() };
    let mut themes: Vec<LocalTheme> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()) && is_css(&e.path()))
        .take(MAX_LISTED)
        .map(|e| {
            let path = e.path();
            LocalTheme { meta: header(&path), file: e.file_name().to_string_lossy().into_owned(), path }
        })
        .collect();
    themes.sort_by_cached_key(|t| t.name().to_lowercase());
    themes
}

fn header(path: &Path) -> rencord::theme::Meta {
    let mut start = Vec::new();
    let read = std::fs::File::open(path).and_then(|f| f.take(HEADER_BYTES).read_to_end(&mut start));
    match read {
        Ok(_) => rencord::theme::meta(&String::from_utf8_lossy(&start)),
        Err(_) => rencord::theme::Meta::default(),
    }
}

/// Copy a theme file into the folder (over one of the same name: a newer
/// copy of the same theme). Where it is now.
pub fn add(from: &Path) -> Result<PathBuf, String> {
    if !is_css(from) {
        return Err(crate::i18n::tr("Only .css files are themes.").into());
    }
    let size = std::fs::metadata(from).map_err(|e| e.to_string())?.len();
    if size > MAX_BYTES {
        return Err(crate::i18n::trf("The file is over {mb} MB, too big for a theme.", &[("mb", &(MAX_BYTES / (1024 * 1024)))]));
    }
    let dir = ensure_dir().map_err(|e| e.to_string())?;
    let name = from.file_name().ok_or_else(|| crate::i18n::tr("That isn't a file.").to_string())?;
    let to = dir.join(name);
    // (Already in the folder: nothing to copy.)
    let same = matches!((std::fs::canonicalize(from), std::fs::canonicalize(&to)), (Ok(a), Ok(b)) if a == b);
    if !same {
        std::fs::copy(from, &to).map_err(|e| e.to_string())?;
    }
    Ok(to)
}

/// What was typed or pasted into the theme box, as a link or a path: the
/// quotes Windows' "Copy as path" adds go, and a `file:///` link becomes
/// its path.
pub fn normalize_source(typed: &str) -> String {
    let s = typed.trim();
    let s = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s).trim();
    match s.strip_prefix("file:///") {
        Some(path) => percent_decode(if cfg!(windows) { path } else { &s["file://".len()..] }),
        None => s.to_string(),
    }
}

/// `%20` and the like back into the characters they stand for (only whole,
/// valid UTF-8 sequences; anything else stays as written).
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |b: u8| (b as char).to_digit(16);
        match (bytes[i], bytes.get(i + 1).and_then(|b| hex(*b)), bytes.get(i + 2).and_then(|b| hex(*b))) {
            (b'%', Some(hi), Some(lo)) => {
                out.push((hi * 16 + lo) as u8);
                i += 3;
            }
            (b, _, _) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_paths_and_links() {
        assert_eq!(normalize_source(r#"  "C:\Users\a\Downloads\Clear Vision.theme.css"  "#), r"C:\Users\a\Downloads\Clear Vision.theme.css");
        assert_eq!(normalize_source("https://example.com/a.css"), "https://example.com/a.css");
        assert_eq!(normalize_source("\"\""), "");
        if cfg!(windows) {
            assert_eq!(normalize_source("file:///C:/Users/a/My%20Theme.css"), "C:/Users/a/My Theme.css");
        } else {
            assert_eq!(normalize_source("file:///home/a/My%20Theme.css"), "/home/a/My Theme.css");
        }
        assert_eq!(percent_decode("a%2"), "a%2");
        assert_eq!(percent_decode("%C3%A9%zz"), "é%zz");
        assert_eq!(percent_decode("%FF"), "%FF");
    }

    #[test]
    fn names_without_a_header() {
        let theme = |file: &str, name: Option<&str>| LocalTheme { path: PathBuf::new(), file: file.into(), meta: rencord::theme::Meta { name: name.map(String::from), ..Default::default() } };
        assert_eq!(theme("ClearVision.theme.css", None).name(), "ClearVision");
        assert_eq!(theme("midnight.css", None).name(), "midnight");
        assert_eq!(theme("x.css", Some("Frosted Glass")).name(), "Frosted Glass");
        assert!(is_css(Path::new("a.CSS")) && !is_css(Path::new("a.css.exe")));
    }
}
