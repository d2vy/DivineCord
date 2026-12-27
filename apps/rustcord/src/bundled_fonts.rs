// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! DivineCord: extra fonts to pick from (Settings, DivineCord, Fonts).
//! The fonts are from Google Fonts under the SIL Open Font License (fonts/extra/OFL-NOTICE.txt).

use std::sync::atomic::{AtomicUsize, Ordering};

pub const FONTS: &[(&str, &[u8])] = &[
    ("Poppins", include_bytes!("../fonts/extra/Poppins.ttf")),
    ("Montserrat", include_bytes!("../fonts/extra/Montserrat.ttf")),
    ("Roboto", include_bytes!("../fonts/extra/Roboto.ttf")),
    ("Open Sans", include_bytes!("../fonts/extra/Open-Sans.ttf")),
    ("Lato", include_bytes!("../fonts/extra/Lato.ttf")),
    ("Nunito", include_bytes!("../fonts/extra/Nunito.ttf")),
    ("Quicksand", include_bytes!("../fonts/extra/Quicksand.ttf")),
    ("Raleway", include_bytes!("../fonts/extra/Raleway.ttf")),
    ("Oswald", include_bytes!("../fonts/extra/Oswald.ttf")),
    ("Playfair Display", include_bytes!("../fonts/extra/Playfair-Display.ttf")),
    ("Comfortaa", include_bytes!("../fonts/extra/Comfortaa.ttf")),
    ("Pacifico", include_bytes!("../fonts/extra/Pacifico.ttf")),
    ("Lobster", include_bytes!("../fonts/extra/Lobster.ttf")),
    ("Dancing Script", include_bytes!("../fonts/extra/Dancing-Script.ttf")),
    ("Bebas Neue", include_bytes!("../fonts/extra/Bebas-Neue.ttf")),
    ("Anton", include_bytes!("../fonts/extra/Anton.ttf")),
    ("Fira Code", include_bytes!("../fonts/extra/Fira-Code.ttf")),
    ("JetBrains Mono", include_bytes!("../fonts/extra/JetBrains-Mono.ttf")),
    ("Source Code Pro", include_bytes!("../fonts/extra/Source-Code-Pro.ttf")),
    ("Inconsolata", include_bytes!("../fonts/extra/Inconsolata.ttf")),
    ("Roboto Mono", include_bytes!("../fonts/extra/Roboto-Mono.ttf")),
    ("Space Grotesk", include_bytes!("../fonts/extra/Space-Grotesk.ttf")),
    ("Outfit", include_bytes!("../fonts/extra/Outfit.ttf")),
    ("Lexend", include_bytes!("../fonts/extra/Lexend.ttf")),
    ("Manrope", include_bytes!("../fonts/extra/Manrope.ttf")),
    ("DM Sans", include_bytes!("../fonts/extra/DM-Sans.ttf")),
    ("Work Sans", include_bytes!("../fonts/extra/Work-Sans.ttf")),
    ("Rubik", include_bytes!("../fonts/extra/Rubik.ttf")),
    ("Karla", include_bytes!("../fonts/extra/Karla.ttf")),
    ("Josefin Sans", include_bytes!("../fonts/extra/Josefin-Sans.ttf")),
    ("Mulish", include_bytes!("../fonts/extra/Mulish.ttf")),
    ("Barlow", include_bytes!("../fonts/extra/Barlow.ttf")),
    ("Titillium Web", include_bytes!("../fonts/extra/Titillium-Web.ttf")),
    ("Exo 2", include_bytes!("../fonts/extra/Exo-2.ttf")),
    ("Orbitron", include_bytes!("../fonts/extra/Orbitron.ttf")),
    ("Press Start 2P", include_bytes!("../fonts/extra/Press-Start-2P.ttf")),
    ("Bangers", include_bytes!("../fonts/extra/Bangers.ttf")),
    ("Caveat", include_bytes!("../fonts/extra/Caveat.ttf")),
    ("Indie Flower", include_bytes!("../fonts/extra/Indie-Flower.ttf")),
    ("Righteous", include_bytes!("../fonts/extra/Righteous.ttf")),
    ("Fredoka", include_bytes!("../fonts/extra/Fredoka.ttf")),
    ("Baloo 2", include_bytes!("../fonts/extra/Baloo-2.ttf")),
    ("Comic Neue", include_bytes!("../fonts/extra/Comic-Neue.ttf")),
    ("Noto Sans", include_bytes!("../fonts/extra/Noto-Sans.ttf")),
    ("Inter", include_bytes!("../fonts/extra/Inter.ttf")),
    ("Sora", include_bytes!("../fonts/extra/Sora.ttf")),
    ("Urbanist", include_bytes!("../fonts/extra/Urbanist.ttf")),
    ("Cinzel", include_bytes!("../fonts/extra/Cinzel.ttf")),
    ("Abril Fatface", include_bytes!("../fonts/extra/Abril-Fatface.ttf")),
    ("Merriweather", include_bytes!("../fonts/extra/Merriweather.ttf")),
    ("Lora", include_bytes!("../fonts/extra/Lora.ttf")),
    ("Bitter", include_bytes!("../fonts/extra/Bitter.ttf")),
    ("Cabin", include_bytes!("../fonts/extra/Cabin.ttf")),
    ("Archivo", include_bytes!("../fonts/extra/Archivo.ttf")),
    ("Teko", include_bytes!("../fonts/extra/Teko.ttf")),
    ("Chakra Petch", include_bytes!("../fonts/extra/Chakra-Petch.ttf")),
    ("Kanit", include_bytes!("../fonts/extra/Kanit.ttf")),
    ("Prompt", include_bytes!("../fonts/extra/Prompt.ttf")),
    ("Varela Round", include_bytes!("../fonts/extra/Varela-Round.ttf")),
    ("Nunito Sans", include_bytes!("../fonts/extra/Nunito-Sans.ttf")),
    ("Alegreya", include_bytes!("../fonts/extra/Alegreya.ttf")),
    ("Alegreya Sans", include_bytes!("../fonts/extra/Alegreya-Sans.ttf")),
    ("Amatic SC", include_bytes!("../fonts/extra/Amatic-SC.ttf")),
    ("Architects Daughter", include_bytes!("../fonts/extra/Architects-Daughter.ttf")),
    ("Archivo Black", include_bytes!("../fonts/extra/Archivo-Black.ttf")),
    ("Arvo", include_bytes!("../fonts/extra/Arvo.ttf")),
    ("Barlow Condensed", include_bytes!("../fonts/extra/Barlow-Condensed.ttf")),
    ("Be Vietnam Pro", include_bytes!("../fonts/extra/Be-Vietnam-Pro.ttf")),
    ("Cantarell", include_bytes!("../fonts/extra/Cantarell.ttf")),
    ("Chivo", include_bytes!("../fonts/extra/Chivo.ttf")),
    ("Cormorant Garamond", include_bytes!("../fonts/extra/Cormorant-Garamond.ttf")),
    ("Crimson Text", include_bytes!("../fonts/extra/Crimson-Text.ttf")),
    ("DM Serif Display", include_bytes!("../fonts/extra/DM-Serif-Display.ttf")),
    ("Domine", include_bytes!("../fonts/extra/Domine.ttf")),
    ("EB Garamond", include_bytes!("../fonts/extra/EB-Garamond.ttf")),
    ("Encode Sans", include_bytes!("../fonts/extra/Encode-Sans.ttf")),
    ("Fira Sans", include_bytes!("../fonts/extra/Fira-Sans.ttf")),
    ("Fira Sans Condensed", include_bytes!("../fonts/extra/Fira-Sans-Condensed.ttf")),
    ("Heebo", include_bytes!("../fonts/extra/Heebo.ttf")),
    ("IBM Plex Sans", include_bytes!("../fonts/extra/IBM-Plex-Sans.ttf")),
    ("IBM Plex Serif", include_bytes!("../fonts/extra/IBM-Plex-Serif.ttf")),
    ("IBM Plex Mono", include_bytes!("../fonts/extra/IBM-Plex-Mono.ttf")),
    ("Inria Sans", include_bytes!("../fonts/extra/Inria-Sans.ttf")),
    ("Jost", include_bytes!("../fonts/extra/Jost.ttf")),
    ("Kalam", include_bytes!("../fonts/extra/Kalam.ttf")),
    ("Kaushan Script", include_bytes!("../fonts/extra/Kaushan-Script.ttf")),
    ("Libre Baskerville", include_bytes!("../fonts/extra/Libre-Baskerville.ttf")),
    ("Libre Franklin", include_bytes!("../fonts/extra/Libre-Franklin.ttf")),
    ("Maven Pro", include_bytes!("../fonts/extra/Maven-Pro.ttf")),
    ("Montserrat Alternates", include_bytes!("../fonts/extra/Montserrat-Alternates.ttf")),
    ("Noto Serif", include_bytes!("../fonts/extra/Noto-Serif.ttf")),
    ("Oxygen", include_bytes!("../fonts/extra/Oxygen.ttf")),
    ("Play", include_bytes!("../fonts/extra/Play.ttf")),
    ("Poiret One", include_bytes!("../fonts/extra/Poiret-One.ttf")),
    ("Quattrocento Sans", include_bytes!("../fonts/extra/Quattrocento-Sans.ttf")),
    ("Questrial", include_bytes!("../fonts/extra/Questrial.ttf")),
    ("Roboto Condensed", include_bytes!("../fonts/extra/Roboto-Condensed.ttf")),
    ("Rokkitt", include_bytes!("../fonts/extra/Rokkitt.ttf")),
    ("Sacramento", include_bytes!("../fonts/extra/Sacramento.ttf")),
    ("Sarabun", include_bytes!("../fonts/extra/Sarabun.ttf")),
    ("Scada", include_bytes!("../fonts/extra/Scada.ttf")),
    ("Secular One", include_bytes!("../fonts/extra/Secular-One.ttf")),
    ("Spectral", include_bytes!("../fonts/extra/Spectral.ttf")),
    ("Squada One", include_bytes!("../fonts/extra/Squada-One.ttf")),
    ("Tangerine", include_bytes!("../fonts/extra/Tangerine.ttf")),
    ("Tinos", include_bytes!("../fonts/extra/Tinos.ttf")),
    ("Varta", include_bytes!("../fonts/extra/Varta.ttf")),
    ("Vollkorn", include_bytes!("../fonts/extra/Vollkorn.ttf")),
    ("Yanone Kaffeesatz", include_bytes!("../fonts/extra/Yanone-Kaffeesatz.ttf")),
    ("Zilla Slab", include_bytes!("../fonts/extra/Zilla-Slab.ttf")),
    ("Space Mono", include_bytes!("../fonts/extra/Space-Mono.ttf")),
    ("Syne", include_bytes!("../fonts/extra/Syne.ttf")),
    ("Red Hat Display", include_bytes!("../fonts/extra/Red-Hat-Display.ttf")),
    ("Red Hat Text", include_bytes!("../fonts/extra/Red-Hat-Text.ttf")),
    ("Public Sans", include_bytes!("../fonts/extra/Public-Sans.ttf")),
    ("Plus Jakarta Sans", include_bytes!("../fonts/extra/Plus-Jakarta-Sans.ttf")),
    ("Overpass", include_bytes!("../fonts/extra/Overpass.ttf")),
    ("Oxanium", include_bytes!("../fonts/extra/Oxanium.ttf")),
    ("Libre Caslon Text", include_bytes!("../fonts/extra/Libre-Caslon-Text.ttf")),
    ("Lexend Deca", include_bytes!("../fonts/extra/Lexend-Deca.ttf")),
    ("League Spartan", include_bytes!("../fonts/extra/League-Spartan.ttf")),
    ("Hanken Grotesk", include_bytes!("../fonts/extra/Hanken-Grotesk.ttf")),
    ("Figtree", include_bytes!("../fonts/extra/Figtree.ttf")),
    ("Epilogue", include_bytes!("../fonts/extra/Epilogue.ttf")),
    ("Cormorant", include_bytes!("../fonts/extra/Cormorant.ttf")),
    ("Bricolage Grotesque", include_bytes!("../fonts/extra/Bricolage-Grotesque.ttf")),
    ("Albert Sans", include_bytes!("../fonts/extra/Albert-Sans.ttf")),
    ("Atkinson Hyperlegible", include_bytes!("../fonts/extra/Atkinson-Hyperlegible.ttf")),
    ("Black Ops One", include_bytes!("../fonts/extra/Black-Ops-One.ttf")),
    ("Bungee", include_bytes!("../fonts/extra/Bungee.ttf")),
    ("Concert One", include_bytes!("../fonts/extra/Concert-One.ttf")),
    ("Creepster", include_bytes!("../fonts/extra/Creepster.ttf")),
    ("Fjalla One", include_bytes!("../fonts/extra/Fjalla-One.ttf")),
    ("Handlee", include_bytes!("../fonts/extra/Handlee.ttf")),
    ("Lilita One", include_bytes!("../fonts/extra/Lilita-One.ttf")),
    ("Monoton", include_bytes!("../fonts/extra/Monoton.ttf")),
    ("Patrick Hand", include_bytes!("../fonts/extra/Patrick-Hand.ttf")),
    ("Rajdhani", include_bytes!("../fonts/extra/Rajdhani.ttf")),
    ("Rubik Mono One", include_bytes!("../fonts/extra/Rubik-Mono-One.ttf")),
    ("VT323", include_bytes!("../fonts/extra/VT323.ttf")),
];

const UNREAD: usize = usize::MAX - 1;
const NONE: usize = usize::MAX;
static CHOSEN: AtomicUsize = AtomicUsize::new(UNREAD);

fn file() -> Option<std::path::PathBuf> {
    crate::paths::config_dir().map(|d| d.join("font.txt"))
}

/// The picked font's place in [`FONTS`], if one is picked.
pub fn chosen_index() -> Option<usize> {
    let mut v = CHOSEN.load(Ordering::Relaxed);
    if v == UNREAD {
        v = file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| FONTS.iter().position(|f| f.0 == s.trim()))
            .unwrap_or(NONE);
        CHOSEN.store(v, Ordering::Relaxed);
    }
    (v != NONE).then_some(v)
}

/// The picked font's file.
pub fn chosen() -> Option<&'static [u8]> {
    chosen_index().and_then(|i| FONTS.get(i)).map(|f| f.1)
}

pub fn set_chosen(i: Option<usize>) {
    CHOSEN.store(i.unwrap_or(NONE), Ordering::Relaxed);
    if let Some(p) = file() {
        let _ = std::fs::write(p, i.and_then(|i| FONTS.get(i)).map(|f| f.0).unwrap_or(""));
    }
}

/// Noto Sans Arabic: where a computer has no Arial (or its Arabic), Arabic letters come from this one.
/// (Not in [`FONTS`]: it is a fallback, not one to pick. Also listed in fonts/extra/manifest.json.)
pub const ARABIC_FALLBACK: &[u8] = include_bytes!("../fonts/extra/NotoSansArabic-Regular.ttf");
