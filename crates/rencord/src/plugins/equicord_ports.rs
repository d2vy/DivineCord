// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! Ports of Equicord plugins that only change the text you send, or that act on
//! a message's text: WriteUpperCase, TalkInReverse, Signature,
//! NormalizeMessageLinks, PolishWording and GoogleThat.
//!
//! The originals' chat-bar toggle buttons and slash commands have no
//! DivineCord equivalent yet; the plugin switch turns each one on and off.

use crate::{ActionOutcome, Category, Cx, MessageAction, Plugin, PluginMeta, PluginSettings, SettingDef};
use discord::model::{Id, Message, OutgoingMessage};
use regex::Regex;
use std::sync::OnceLock;

fn blocked_list(text: &str) -> Vec<String> {
    text.split(',').map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect()
}

/// Runs `f` on the text between code spans and fenced blocks (which stay as they are).
/// The flag is true for the stretch at the very start of the text.
fn outside_code(text: &str, mut f: impl FnMut(&str, bool) -> String) -> String {
    static CODE: OnceLock<Regex> = OnceLock::new();
    let re = CODE.get_or_init(|| Regex::new(r"(?s)```.*?```|`[^`\n]*`").unwrap());
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for m in re.find_iter(text) {
        out.push_str(&f(&text[last..m.start()], last == 0));
        out.push_str(m.as_str());
        last = m.end();
    }
    out.push_str(&f(&text[last..], last == 0));
    out
}

/// The first letter of each sentence in upper case, except sentences that start
/// with one of `blocked`. `cap_first` is false when the text continues something.
fn capitalise_sentences(text: &str, blocked: &[String], cap_first: bool) -> String {
    let mut parts: Vec<(&str, bool)> = Vec::new();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut start = 0usize;
    let mut k = 0usize;
    while k < chars.len() {
        let (i, c) = chars[k];
        if c.is_whitespace() {
            let mut m = k;
            while m < chars.len() && chars[m].1.is_whitespace() {
                m += 1;
            }
            let j = chars.get(m).map_or(text.len(), |b| b.0);
            let sentence = &text[start..i];
            let core = sentence.trim_end_matches(['\'', '"', ')', ']']);
            if core.ends_with(['.', '!', '?']) {
                parts.push((sentence, false));
                parts.push((&text[i..j], true));
                start = j;
            }
            k = m;
        } else {
            k += 1;
        }
    }
    parts.push((&text[start..], false));

    let mut out = String::with_capacity(text.len());
    for (n, (part, space)) in parts.into_iter().enumerate() {
        let lower = part.to_lowercase();
        if space || (n == 0 && !cap_first) || blocked.iter().any(|w| lower.starts_with(w.as_str())) {
            out.push_str(part);
            continue;
        }
        let mut cs = part.chars();
        if let Some(first) = cs.next() {
            out.extend(first.to_uppercase());
            out.push_str(cs.as_str());
        }
    }
    out
}

// ---------------------------------------------------------------------------

pub struct WriteUpperCase;

fn write_upper(text: &str, setting: &str) -> String {
    let mut blocked = blocked_list(setting);
    if blocked.is_empty() {
        blocked = ["http", "https", "ok"].iter().map(|s| s.to_string()).collect();
    }
    outside_code(text, |gap, first| capitalise_sentences(gap, &blocked, first))
}

impl Plugin for WriteUpperCase {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "WriteUpperCase",
            name: "WriteUpperCase",
            description: "Capitalises the first letter of each sentence in the messages you send.",
            authors: &["DivineCord", "Samwich", "KrystalSkull"],
            vencord_equivalent: Some("WriteUpperCase"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::text(
            "blockedWords",
            "Words not to capitalise",
            "A sentence that starts with one of these is left alone (separate them with commas). Empty means: http, https, ok.",
            "http, https, ok",
            false,
        )]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        msg.content = write_upper(&msg.content, &cx.settings.text("blockedWords"));
        true
    }

    fn before_edit(&mut self, cx: &Cx, _channel: Id, content: &mut String) -> bool {
        *content = write_upper(content, &cx.settings.text("blockedWords"));
        true
    }
}

// ---------------------------------------------------------------------------

pub struct TalkInReverse;

impl Plugin for TalkInReverse {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "TalkInReverse",
            name: "TalkInReverse",
            description: "Reverses the text of every message you send. Turn the plugin off to talk normally again.",
            authors: &["DivineCord", "Tolgchu"],
            vencord_equivalent: Some("TalkInReverse"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        msg.content = msg.content.chars().rev().collect();
        true
    }
}

// ---------------------------------------------------------------------------

pub struct Signature;

impl Plugin for Signature {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "Signature",
            name: "Signature",
            description: "Adds a signature line to the end of the messages you send.",
            authors: &["DivineCord", "Samwich", "KrystalSkull"],
            vencord_equivalent: Some("Signature"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("name", "Signature", "The line added under your messages. Empty means: a chronic discord user.", "a chronic discord user", false),
            SettingDef::text("textHeader", "Line start", "What comes before the signature, like > for a quote. Empty means: >", ">", false),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if msg.content.trim().is_empty() {
            return true;
        }
        let name = cx.settings.text("name");
        let name = if name.trim().is_empty() { "a chronic discord user".to_string() } else { name };
        let header = cx.settings.text("textHeader");
        let header = if header.trim().is_empty() { ">".to_string() } else { header };
        let signed = format!("{}\n{} {}", msg.content, header.trim(), name.trim());
        // (Discord stops a message at 2000 characters; a signature never makes one fail.)
        if signed.chars().count() <= 2000 {
            msg.content = signed;
        }
        true
    }
}

// ---------------------------------------------------------------------------

pub struct NormalizeMessageLinks;

fn normalise_links(text: &str) -> String {
    text.replace("://canary.discord.com/", "://discord.com/").replace("://ptb.discord.com/", "://discord.com/")
}

impl Plugin for NormalizeMessageLinks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "NormalizeMessageLinks",
            name: "NormalizeMessageLinks",
            description: "Strips canary and ptb from Discord links in the messages you send.",
            authors: &["DivineCord", "bb010g"],
            vencord_equivalent: Some("NormalizeMessageLinks"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        msg.content = normalise_links(&msg.content);
        true
    }

    fn before_edit(&mut self, _cx: &Cx, _channel: Id, content: &mut String) -> bool {
        *content = normalise_links(content);
        true
    }
}

// ---------------------------------------------------------------------------

pub struct PolishWording;

const MISSING: &[(&str, &str)] = &[
    ("dont", "don't"),
    ("cant", "can't"),
    ("wont", "won't"),
    ("isnt", "isn't"),
    ("arent", "aren't"),
    ("wasnt", "wasn't"),
    ("werent", "weren't"),
    ("doesnt", "doesn't"),
    ("didnt", "didn't"),
    ("couldnt", "couldn't"),
    ("shouldnt", "shouldn't"),
    ("wouldnt", "wouldn't"),
    ("hasnt", "hasn't"),
    ("havent", "haven't"),
    ("hadnt", "hadn't"),
    ("im", "I'm"),
    ("ive", "I've"),
    ("youre", "you're"),
    ("theyre", "they're"),
    ("thats", "that's"),
    ("whats", "what's"),
    ("theres", "there's"),
    ("heres", "here's"),
];

const EXPAND: &[(&str, &str)] = &[
    ("don't", "do not"),
    ("can't", "cannot"),
    ("won't", "will not"),
    ("isn't", "is not"),
    ("aren't", "are not"),
    ("wasn't", "was not"),
    ("weren't", "were not"),
    ("doesn't", "does not"),
    ("didn't", "did not"),
    ("couldn't", "could not"),
    ("shouldn't", "should not"),
    ("wouldn't", "would not"),
    ("hasn't", "has not"),
    ("haven't", "have not"),
    ("hadn't", "had not"),
    ("i'm", "I am"),
    ("i've", "I have"),
    ("you're", "you are"),
    ("they're", "they are"),
    ("that's", "that is"),
    ("what's", "what is"),
    ("there's", "there is"),
    ("here's", "here is"),
    ("it's", "it is"),
];

fn restore_case(original: &str, replacement: &str) -> String {
    let letters: Vec<char> = original.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() > 1 && letters.iter().all(|c| c.is_uppercase()) {
        return replacement.to_uppercase();
    }
    if original.chars().next().is_some_and(|c| c.is_uppercase()) {
        let mut cs = replacement.chars();
        return match cs.next() {
            Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
            None => String::new(),
        };
    }
    replacement.to_string()
}

fn replace_words(text: &str, table: &[(&str, &str)]) -> String {
    let alternation = table.iter().map(|(from, _)| regex::escape(from)).collect::<Vec<_>>().join("|");
    let Ok(re) = Regex::new(&format!(r"(?i)\b({alternation})\b")) else {
        return text.to_string();
    };
    re.replace_all(text, |caps: &regex::Captures| {
        let found = &caps[0];
        let lower = found.to_lowercase();
        match table.iter().find(|(from, _)| *from == lower) {
            Some((_, to)) => restore_case(found, to),
            None => found.to_string(),
        }
    })
    .into_owned()
}

/// A lone "i" becomes "I" (not in "i.e.").
fn capital_i(text: &str) -> String {
    static LONE: OnceLock<Regex> = OnceLock::new();
    let re = LONE.get_or_init(|| Regex::new(r"\bi\b").unwrap());
    re.replace_all(text, |caps: &regex::Captures| {
        let end = caps.get(0).map_or(0, |m| m.end());
        if text[end..].starts_with('.') {
            "i".to_string()
        } else {
            "I".to_string()
        }
    })
    .into_owned()
}

/// A full stop after each line that ends in a letter or digit (not after a link).
fn add_periods(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let stripped = line.trim_end();
            let ends_plain = stripped.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());
            let ends_link = stripped.rsplit(char::is_whitespace).next().is_some_and(|w| w.starts_with("http://") || w.starts_with("https://") || w.starts_with("www."));
            if ends_plain && !ends_link {
                format!("{stripped}.")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn roll(percent: f64) -> bool {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    ((n % 100) as f64) + 0.5 < percent
}

fn polish(text: &str, s: &PluginSettings) -> String {
    let blocked = blocked_list(&s.text("blockedWords"));
    let (apostrophes, expand, capitals, punctuate) = (s.bool("fixApostrophes"), s.bool("expandContractions"), s.bool("fixCapitalization"), s.bool("fixPunctuation"));
    let mut out = outside_code(text, |gap, first| {
        let mut t = gap.to_string();
        if apostrophes || expand {
            t = replace_words(&t, MISSING);
        }
        if capitals {
            t = capitalise_sentences(&t, &blocked, first);
            t = capital_i(&t);
        }
        if expand {
            t = replace_words(&t, EXPAND);
        }
        t
    });
    if punctuate && !text.contains('`') && roll(s.number("fixPunctuationFrequency")) {
        out = add_periods(&out);
    }
    out
}

impl Plugin for PolishWording {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "PolishWording",
            name: "PolishWording",
            description: "Tidies the messages you send: missing apostrophes, capital letters, full stops. See its settings.",
            authors: &["DivineCord", "Samwich", "WKoA"],
            vencord_equivalent: Some("PolishWording"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("fixApostrophes", "Fix apostrophes", "Dont becomes don't, im becomes I'm.", true),
            SettingDef::bool("expandContractions", "Expand contractions", "Don't becomes do not.", false),
            SettingDef::bool("fixCapitalization", "Capitalise sentences", "Each sentence starts with a capital letter.", false),
            SettingDef::bool("fixPunctuation", "Add full stops", "A line that ends in a letter or digit gets a full stop.", false),
            SettingDef::number("fixPunctuationFrequency", "Full stop chance (%)", "How often a full stop is added. Some people find them cold.", 100.0, 0.0, 100.0),
            SettingDef::text("blockedWords", "Words not to capitalise", "Sentences starting with these stay as they are (separate them with commas).", "", false),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        msg.content = polish(&msg.content, cx.settings);
        true
    }

    fn before_edit(&mut self, cx: &Cx, _channel: Id, content: &mut String) -> bool {
        *content = polish(content, cx.settings);
        true
    }
}

// ---------------------------------------------------------------------------

pub struct GoogleThat;

/// (setting value, label, address the message's text is appended to).
const ENGINES: &[(&str, &str, &str)] = &[
    ("google", "Google", "https://www.google.com/search?q="),
    ("bing", "Bing", "https://www.bing.com/search?q="),
    ("duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q="),
    ("yahoo", "Yahoo", "https://search.yahoo.com/search?p="),
    ("yandex", "Yandex", "https://yandex.com/search/?text="),
    ("ecosia", "Ecosia", "https://www.ecosia.org/search?q="),
    ("letmegooglethat", "LetMeGoogleThatForYou", "https://letmegooglethat.com/?q="),
];

fn engine(setting: &str) -> &'static (&'static str, &'static str, &'static str) {
    ENGINES.iter().find(|e| e.0 == setting).unwrap_or(&ENGINES[0])
}

fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

impl Plugin for GoogleThat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "GoogleThat",
            name: "GoogleThat",
            description: "Adds \"Search the Web\" to a message's menu: searches the message's text in your browser.",
            authors: &["DivineCord", "Equicord"],
            vencord_equivalent: Some("GoogleThat"),
            default_enabled: false,
            category: Category::Utility,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::select(
            "engine",
            "Search engine",
            "Where a message's text is searched.",
            "google",
            &[
                ("google", "Google"),
                ("bing", "Bing"),
                ("duckduckgo", "DuckDuckGo"),
                ("yahoo", "Yahoo"),
                ("yandex", "Yandex"),
                ("ecosia", "Ecosia"),
                ("letmegooglethat", "LetMeGoogleThatForYou"),
            ],
        )]
    }

    fn message_actions(&self, cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        if msg.content.trim().is_empty() {
            return Vec::new();
        }
        let e = engine(&cx.settings.text("engine"));
        vec![MessageAction { id: "search", label: format!("Search the Web ({})", e.1), danger: false, hover_bar: None }]
    }

    fn run_message_action(&mut self, cx: &Cx, action: &str, msg: &mut Message) -> ActionOutcome {
        if action != "search" {
            return ActionOutcome::Nothing;
        }
        let text: String = msg.content.chars().take(500).collect();
        ActionOutcome::OpenUrl(format!("{}{}", engine(&cx.settings.text("engine")).2, percent_encode(text.trim())))
    }
}

// ---------------------------------------------------------------------------

pub struct MoreCommands;

/// A pseudo-random number below `n` (time, a counter and a mixing step: plenty for dice and coins).
fn random_below(n: u64) -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
    let mut x = nanos ^ COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    if n == 0 { 0 } else { x % n }
}

const ANSWERS: &[&str] = &[
    "It is certain.", "Without a doubt.", "Yes, definitely.", "You may rely on it.", "As I see it, yes.", "Most likely.",
    "Signs point to yes.", "Reply hazy, try again.", "Ask again later.", "Better not tell you now.", "Don't count on it.",
    "My reply is no.", "My sources say no.", "Very doubtful.",
];

/// Turns a message that starts with one of MoreCommands' commands into the text it stands for.
fn run_command(text: &str) -> Option<String> {
    let text = text.trim();
    let (name, rest) = text.split_once(char::is_whitespace).map_or((text, ""), |(a, b)| (a, b.trim()));
    match name.to_lowercase().as_str() {
        "/choose" => {
            let options: Vec<&str> = rest.split(',').map(str::trim).filter(|o| !o.is_empty()).collect();
            if options.len() < 2 {
                return None;
            }
            Some(format!("I choose: **{}**", options[random_below(options.len() as u64) as usize]))
        }
        "/rolldice" => {
            let sides: u64 = if rest.is_empty() { 6 } else { rest.parse().ok().filter(|n| *n >= 2)? };
            Some(format!("🎲 Rolled a d{sides}: **{}**", random_below(sides) + 1))
        }
        "/flipcoin" => Some(format!("🪙 {}", if random_below(2) == 0 { "Heads" } else { "Tails" })),
        "/ask" => {
            if rest.is_empty() {
                return None;
            }
            Some(format!("{rest}\n🎱 {}", ANSWERS[random_below(ANSWERS.len() as u64) as usize]))
        }
        "/randomnumber" => {
            let mut nums = rest.split_whitespace().filter_map(|n| n.parse::<i64>().ok());
            let (a, b) = (nums.next()?, nums.next()?);
            let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
            Some(format!("🔢 {}", lo + random_below((hi - lo + 1) as u64) as i64))
        }
        "/gettime" => {
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
            Some(format!("It is <t:{secs}:F> (<t:{secs}:R>)"))
        }
        _ => None,
    }
}

impl Plugin for MoreCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "MoreCommands",
            name: "MoreCommands",
            description: "Type /choose a, b, c, /rolldice 20, /flipcoin, /ask a question, /randomnumber 1 100 or /gettime and the message turns into the answer.",
            authors: &["DivineCord", "Equicord"],
            vencord_equivalent: Some("MoreCommands"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if let Some(text) = run_command(&msg.content) {
            msg.content = text;
        }
        true
    }
}

// ---------------------------------------------------------------------------
// Text plugins written for DivineCord: each changes the words of the messages you send
// (links, mentions, emojis and code are left alone).

/// Runs `f` on each word outside code, skipping links, mentions, `:emojis:` and commands.
fn map_words(text: &str, f: impl Fn(&str) -> String) -> String {
    outside_code(text, |gap, _| {
        let mut out = String::with_capacity(gap.len());
        for piece in gap.split_inclusive(char::is_whitespace) {
            let word = piece.trim_end_matches(char::is_whitespace);
            let tail = &piece[word.len()..];
            let protected = word.starts_with("http")
                || word.starts_with('<')
                || word.starts_with('@')
                || word.starts_with('/')
                || (word.len() > 2 && word.starts_with(':') && word.ends_with(':'));
            if protected {
                out.push_str(word);
            } else {
                out.push_str(&f(word));
            }
            out.push_str(tail);
        }
        out
    })
}

fn uwu(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::with_capacity(word.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        match c {
            'r' | 'l' => out.push('w'),
            'R' | 'L' => out.push('W'),
            'n' | 'N' if chars.get(i + 1).is_some_and(|n| "aeiouAEIOU".contains(*n)) => {
                out.push(c);
                out.push(if c == 'n' { 'y' } else { 'Y' });
            }
            _ => out.push(c),
        }
    }
    out
}

fn vaporwave(word: &str) -> String {
    word.chars().map(|c| if ('!'..='~').contains(&c) { char::from_u32(c as u32 + 0xFEE0).unwrap_or(c) } else { c }).collect()
}

fn mocking(word: &str) -> String {
    word.chars().enumerate().flat_map(|(i, c)| if i % 2 == 0 { c.to_lowercase().collect::<Vec<_>>() } else { c.to_uppercase().collect::<Vec<_>>() }).collect()
}

fn leet(word: &str) -> String {
    word.chars()
        .map(|c| match c.to_ascii_lowercase() {
            'a' => '4',
            'e' => '3',
            'i' => '1',
            'o' => '0',
            's' => '5',
            't' => '7',
            _ => c,
        })
        .collect()
}

fn spaced(word: &str) -> String {
    word.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
}

macro_rules! text_plugin {
    ($ty:ident, $id:literal, $desc:literal, $f:expr) => {
        pub struct $ty;

        impl Plugin for $ty {
            fn meta(&self) -> PluginMeta {
                PluginMeta {
                    id: $id,
                    name: $id,
                    description: $desc,
                    authors: &["DivineCord"],
                    vencord_equivalent: None,
                    default_enabled: false,
                    category: Category::Chat,
                }
            }

            fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
                let f: fn(&str) -> String = $f;
                msg.content = map_words(&msg.content, f);
                true
            }

            fn before_edit(&mut self, _cx: &Cx, _channel: Id, content: &mut String) -> bool {
                let f: fn(&str) -> String = $f;
                *content = map_words(content, f);
                true
            }
        }
    };
}

text_plugin!(UwUify, "UwUify", "Makes everything you send sound like this: hewwo, how awe you?", uwu);
text_plugin!(Vaporwave, "Vaporwave", "Turns the words you send into ｆｕｌｌｗｉｄｔｈ ｔｅｘｔ.", vaporwave);
text_plugin!(MockingCase, "MockingCase", "wRiTeS yOuR mEsSaGeS lIkE tHiS.", mocking);
text_plugin!(LeetSpeak, "LeetSpeak", "Writes your messages in 1337 5p34k.", leet);
text_plugin!(SpaceOut, "SpaceOut", "S p a c e s   o u t   e v e r y   l e t t e r.", spaced);

pub struct Clap;

impl Plugin for Clap {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "Clap",
            name: "Clap",
            description: "Puts 👏 between 👏 the 👏 words 👏 you 👏 send.",
            authors: &["DivineCord"],
            vencord_equivalent: None,
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if !msg.content.contains('`') {
            msg.content = msg.content.split_whitespace().collect::<Vec<_>>().join(" 👏 ");
        }
        true
    }
}

// ---------------------------------------------------------------------------

/// The switch for the ghosts in the DM list (the list itself draws them).
pub struct GhostedDms;

impl Plugin for GhostedDms {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "Ghosted",
            name: "Ghosted",
            description: "A ghost next to a DM whose last message still waits for your reply: white after an hour, red after a day, purple after a week, black after a month.",
            authors: &["DivineCord", "Equicord"],
            vencord_equivalent: Some("Ghosted"),
            default_enabled: true,
            category: Category::Chat,
        }
    }
}

// ---------------------------------------------------------------------------

pub struct HoldYourTongue;

impl Plugin for HoldYourTongue {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "HoldYourTongue",
            name: "HoldYourTongue",
            description: "Stops a message from being sent when it has one of the words you chose to hold back.",
            authors: &["DivineCord", "PlotTwist"],
            vencord_equivalent: Some("HoldYourTongue"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::text("keywords", "Words to hold back", "Separated by commas. Capital letters don't matter.", "", false)]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        let words = blocked_list(&cx.settings.text("keywords"));
        let lower = msg.content.to_lowercase();
        !words.iter().any(|w| lower.contains(w.as_str()))
    }
}

// ---------------------------------------------------------------------------

pub struct QuickMention;

impl Plugin for QuickMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "QuickMention",
            name: "QuickMention",
            description: "A button on other people's messages that adds a mention of them to your message box.",
            authors: &["DivineCord", "PlotTwist"],
            vencord_equivalent: Some("QuickMention"),
            default_enabled: true,
            category: Category::Chat,
        }
    }

    fn message_actions(&self, cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        if cx.me == Some(msg.author.id) {
            return Vec::new();
        }
        vec![MessageAction { id: "mention", label: "Mention".to_string(), danger: false, hover_bar: Some(crate::ActionIcon::Mention) }]
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, msg: &mut Message) -> ActionOutcome {
        if action != "mention" {
            return ActionOutcome::Nothing;
        }
        ActionOutcome::Insert(format!("<@{}> ", msg.author.id))
    }
}

// ---------------------------------------------------------------------------

pub struct QuickDelete;

impl Plugin for QuickDelete {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "QuickDelete",
            name: "QuickDelete",
            description: "A button on your own messages that deletes them at once, without asking.",
            authors: &["DivineCord"],
            vencord_equivalent: Some("QuickDelete"),
            default_enabled: false,
            category: Category::Chat,
        }
    }

    fn message_actions(&self, cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        if cx.me != Some(msg.author.id) {
            return Vec::new();
        }
        vec![MessageAction { id: "quickdelete", label: "Quick Delete".to_string(), danger: true, hover_bar: Some(crate::ActionIcon::Delete) }]
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, _msg: &mut Message) -> ActionOutcome {
        if action == "quickdelete" {
            ActionOutcome::DeleteMessage
        } else {
            ActionOutcome::Nothing
        }
    }
}
