// Twin of NIRULOCK src/config.rs. The settings differ by design (screensaver.toml
// here, lock.toml there), but the theme and palette loading is shared: port a
// fix to both repositories.
//! `~/.config/niruui/screensaver.toml`
//!
//! The NIRU desktop programs share one directory for their settings so they
//! can be found in one place, but each program has its own file and never
//! reads the others'. That means installing one, two or all of them is fine.

use crate::{palette, Result};
use std::path::Path;

pub const DEFAULT_PATH: &str = "screensaver.toml";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Minimal,
    Terminal,
    Runic,
    Corner,
    Cava,
}

impl Layout {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "minimal" => Some(Self::Minimal),
            "terminal" => Some(Self::Terminal),
            "runic" => Some(Self::Runic),
            "corner" => Some(Self::Corner),
            "cava" => Some(Self::Cava),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Minimal => "minimal",
            Self::Terminal => "terminal",
            Self::Runic => "runic",
            Self::Corner => "corner",
            Self::Cava => "cava",
        }
    }
}

/// What the screensaver shows. `clock` is the classic composition with its
/// five layouts; the others are separate scenes in `crate::scenes`. The
/// default is `haxxrain-calm` (0.33.0; `clock` before).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Clock,
    Photos,
    Dark,
    DarkSid,
    /// "NIRUX ascii": the banner typed out, see `crate::scenes::ascii`.
    Ascii,
    AsciiSid,
    /// A realtime demoscene demo by NIRUDEMO, see `crate::scenes::demo`.
    Demo,
    /// NIRUX as a C64 demo, see `crate::scenes::c64`.
    C64,
    C64Sid,
    /// A 1970s hi-fi rack, see `crate::scenes::vintage`.
    Hifi,
    /// A split-flap board, see `crate::scenes::vintage`.
    Board,
    /// A 1940s film noir room, see `crate::scenes::vintage`.
    Noir,
    /// NIRUX haxxrain: binary rain behind the chrome NIRUX logo, see
    /// `crate::scenes::haxxrain`.
    Haxxrain,
    /// NIRUX haxxrain calm: haxxrain without the decoded bands, the clock
    /// under the logo.
    HaxxrainCalm,
    /// NIRUX afkclock: a big segment clock in dim phosphor, the time away
    /// under it, see `crate::scenes::afk`.
    AfkClock,
    /// NIRUX ready: an 8-bit start screen that types a small program,
    /// see `crate::scenes::ready`.
    Ready,
    Shuffle,
}

impl Scene {
    /// Every scene, in the order the picker lists them.
    pub const ALL: [Scene; 17] = [
        Scene::Clock,
        Scene::Photos,
        Scene::Dark,
        Scene::DarkSid,
        Scene::Ascii,
        Scene::AsciiSid,
        Scene::Demo,
        Scene::C64,
        Scene::C64Sid,
        Scene::Hifi,
        Scene::Board,
        Scene::Noir,
        Scene::Haxxrain,
        Scene::HaxxrainCalm,
        Scene::AfkClock,
        Scene::Ready,
        Scene::Shuffle,
    ];

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "clock" => Some(Self::Clock),
            "photos" => Some(Self::Photos),
            "dark" => Some(Self::Dark),
            "dark-sid" => Some(Self::DarkSid),
            "ascii" => Some(Self::Ascii),
            "ascii-sid" => Some(Self::AsciiSid),
            "demo" => Some(Self::Demo),
            "c64" => Some(Self::C64),
            "c64-sid" => Some(Self::C64Sid),
            "hifi" => Some(Self::Hifi),
            "board" => Some(Self::Board),
            "noir" => Some(Self::Noir),
            "haxxrain" => Some(Self::Haxxrain),
            "haxxrain-calm" => Some(Self::HaxxrainCalm),
            "afkclock" => Some(Self::AfkClock),
            "ready" => Some(Self::Ready),
            "shuffle" => Some(Self::Shuffle),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clock => "clock",
            Self::Photos => "photos",
            Self::Dark => "dark",
            Self::DarkSid => "dark-sid",
            Self::Ascii => "ascii",
            Self::AsciiSid => "ascii-sid",
            Self::Demo => "demo",
            Self::C64 => "c64",
            Self::C64Sid => "c64-sid",
            Self::Hifi => "hifi",
            Self::Board => "board",
            Self::Noir => "noir",
            Self::Haxxrain => "haxxrain",
            Self::HaxxrainCalm => "haxxrain-calm",
            Self::AfkClock => "afkclock",
            Self::Ready => "ready",
            Self::Shuffle => "shuffle",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Clock => "Large clock with the spectrum or a quote (five layouts)",
            Self::Photos => "Slide show with a slow drift and a small clock",
            Self::Dark => "Black, only the NIRUX line gliding across each screen",
            Self::DarkSid => {
                "As dark, with the NIRUX music (or the [pause_music] folder) when nothing else plays"
            }
            Self::Ascii => "NIRUX ascii: the NIRUX banner typed out, A MINIMAL X11 DESKTOP below",
            Self::AsciiSid => {
                "As ascii, with the NIRUX music (or the [pause_music] folder) when nothing else plays"
            }
            Self::Demo => "A realtime demoscene demo by NIRUDEMO on each screen, silent",
            Self::C64 => "NIRUX as a C64 demo: rasters, logo, scroller, sphere, Yggdrasil; silent",
            Self::C64Sid => {
                "As c64, with the NIRUX music (or the [pause_music] folder) and effects on the beat"
            }
            Self::Hifi => "A 1970s hi-fi rack: VU needles on NIRUAUVI's levels, a cassette that turns with the music",
            Self::Board => "A split-flap board: away since, now playing, next meeting, a quote; private by default",
            Self::Noir => "A 1940s film noir room: rain on the window, blinds, a typed quote, the clock; silent",
            Self::Haxxrain => "NIRUX haxxrain: binary rain behind the chrome NIRUX logo, decoded text gliding by; silent",
            Self::HaxxrainCalm => "NIRUX haxxrain calm: the binary rain and the chrome NIRUX logo with the clock under it, no text gliding by; silent",
            Self::AfkClock => "NIRUX afkclock: a big segment clock in dim phosphor (vfd, amber, flip or accent), the time away under it, the NIRUX logo; silent",
            Self::Ready => "NIRUX ready: an 8-bit start screen that types LIST and RUN once a minute, the time, the time away and the day's quote; silent",
            Self::Shuffle => "Another scene from the shuffle list every time",
        }
    }
}

/// The default `shuffle` list.
pub const DEFAULT_SHUFFLE: [Scene; 3] = [Scene::Clock, Scene::Photos, Scene::Dark];
/// The default slide show folder (NIRUX installs the theme wallpapers there).
pub const DEFAULT_PHOTOS_FOLDER: &str = "~/Pictures/Wallpapers/NIRU";

#[derive(Clone, Debug)]
pub struct Config {
    /// What is shown: see [`Scene`].
    pub scene: Scene,
    /// The scenes `shuffle` picks from.
    pub shuffle: Vec<Scene>,
    /// The `photos` folder, as written (`~/` allowed).
    pub photos_folder: String,
    /// Seconds each photo stays.
    pub photos_seconds: u32,
    pub font_path: Option<String>,
    pub rune_font_path: Option<String>,
    /// The `runic` layout carves a Hávamál stanza in Nirufont Elderfuthark
    /// Carved over its Latin text (plain text without that font). On by
    /// default; false keeps the rune row ornament.
    pub quote_runes: bool,
    pub font_size: f32,
    pub layout: Layout,
    /// Draw the CAVA spectrum in the `cava` layout.
    pub visualizer: bool,
    /// What the `cava` layout's panel shows: `auto` (the spectrum while
    /// music plays, quotes otherwise), `cava`, `quotes` or `none`.
    /// `visualizer = false` without `visual` means `none`.
    pub visual: crate::visual::Mode,
    /// Where the spectrum comes from: `auto` (NIRUAUVI's shared service
    /// when it is installed, else CAVA), `niruauvi` or `cava`.
    pub spectrum_source: nirukit::retro::cava::Source,
    /// How NIRUAUVI's spectrum moves: `calm` (default), `balanced` or
    /// `direct`. CAVA keeps its own smoothing.
    pub spectrum_smoothing: nirukit::retro::cava::Smoothing,
    /// Patterns of the quote collections to show (`quotes`), default `*`.
    pub quotes: Vec<String>,
    pub clock_size: f32,
    /// Start the screensaver after this many minutes of idle time.
    pub idle_minutes: u32,
    /// Lock the screen this many minutes after the screensaver appeared.
    /// 0 disables locking. Read by NIRUIDLE.
    pub lock_after_minutes: u32,
    /// Turn the display off this many minutes after the screen locked.
    /// 0 disables it. Read by NIRUIDLE.
    pub dpms_off_minutes: u32,
    /// Deprecated compatibility input. Never dismisses a lock screen.
    pub lock_timeout_minutes: u32,
    /// Show "away for ..." once the screen has been idle this long.
    pub show_away_after_seconds: u32,
    /// Dismiss when the pointer moves more than [`MOTION_DISMISS_PX`] from
    /// where it was when the saver appeared. Off by default, so a bumped desk
    /// does not wake the screen.
    pub dismiss_on_motion: bool,
    /// Show the playing MPRIS track under the CAVA spectrum.
    pub show_media: bool,
    /// Skip the 300 ms fade-in.
    pub reduced_motion: bool,
    /// Draw the machine's hostname under the clock. Off by default, so a
    /// screen left in a shared place does not name the machine.
    pub show_hostname: bool,
    /// On battery (NIRUWM's frugal mode, `_NIRUX_FRUGAL` = "1" on the root),
    /// show the still dark scene instead of the chosen one. Off by default:
    /// the chosen scene runs on battery as it does on the charger.
    pub battery_saver: bool,
    /// `[afkclock]`: the afkclock scene's style and time away.
    pub afkclock: crate::afkclock::Settings,
    /// `[ready]`: the ready scene's colours, border, CRT and lines.
    pub ready: nirukit::retro::ready::Settings,
    /// Show the lock's look: when NIRULOCK's layout has a matching scene,
    /// that scene with the lock's own settings for it. Off by default.
    pub follow_lock: bool,
    pub palette: palette::Palette,
}

/// How far the pointer must move to dismiss with `dismiss_on_motion`.
pub const MOTION_DISMISS_PX: i32 = 24;

/// The built-in suite themes, for a component that does not carry the
/// theme files itself. Only the text colours are used: the saver and locker
/// keep an opaque black background so nothing behind them can show through.
fn builtin_palette(name: &str) -> Option<palette::Palette> {
    let (foreground, muted, border, focus) = match name {
        "niru-noir" => (0xe5e5e5, 0xa8a8a8, 0x2a2a2d, 0x5a5a60),
        "niru-nord" => (0xeceff4, 0x9aa5b1, 0x3b4252, 0x88c0d0),
        "niru-satie" => (0xdedad4, 0x8f8b86, 0x2a2724, 0xb08d7d),
        "niru-carl-larsson" => (0x3b3228, 0x7d6f5f, 0xd8cdbb, 0xa63d2f),
        "niru-forest-vigil" => (0xd8ded2, 0x96a292, 0x2b362c, 0x8aa87e),
        "niru-blood-of-urdr" => (0xe8d6cf, 0xb09a92, 0x3a1d1b, 0xc96050),
        "niru-root-and-stone" => (0xeadfd2, 0xb5a08c, 0x3a2a1e, 0xc19768),
        "niru-blue-horizon" => (0xdce6eb, 0x93a6b2, 0x243846, 0x86aec8),
        "niru-the-norns" => (0xece9e4, 0xa6a19b, 0x3b3936, 0xc9c2b9),
        "niru-winter-nights" => (0xead9c3, 0xb9aa9a, 0x4e5157, 0xd8c4aa),
        _ => return None,
    };
    Some(palette::Palette {
        background: 0x000000,
        foreground,
        muted,
        border,
        focus,
    })
}

/// Versioned appearance contract. Invalid input is ignored; the working theme
/// stays in effect. The saver always renders on opaque black.
fn appearance_value(base: &Path) -> Option<toml::Value> {
    let path = base.join("niruwm/appearance.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => {
            eprintln!("niruscreensaver: {}: {e}", path.display());
            return None;
        }
    };
    let value: toml::Value = match text.parse() {
        Ok(value) => value,
        Err(e) => {
            eprintln!("niruscreensaver: {}: {e}", path.display());
            return None;
        }
    };
    if value.get("schema").and_then(|v| v.as_integer()) != Some(1) {
        eprintln!(
            "niruscreensaver: {}: unsupported appearance schema",
            path.display()
        );
        return None;
    }
    if let Some(colors) = value.get("colors") {
        let Some(colors) = colors.as_table() else {
            eprintln!(
                "niruscreensaver: {}: colors must be a table",
                path.display()
            );
            return None;
        };
        for colour in colors.values() {
            let Some(text) = colour.as_str() else {
                eprintln!(
                    "niruscreensaver: {}: colours must be strings",
                    path.display()
                );
                return None;
            };
            if palette::parse_hex(text).is_none() {
                eprintln!(
                    "niruscreensaver: {}: invalid colour {text:?}",
                    path.display()
                );
                return None;
            }
        }
    }
    if let Some(size) = value.get("font").and_then(|font| font.get("size")) {
        if !size
            .as_float()
            .is_some_and(|size| size.is_finite() && size > 0.0)
        {
            eprintln!(
                "niruscreensaver: {}: font.size must be positive",
                path.display()
            );
            return None;
        }
    }
    Some(value)
}

fn appearance_colour(appearance: &toml::Value, key: &str) -> Option<String> {
    appearance
        .get("colors")?
        .get(key)?
        .as_str()
        .map(str::to_string)
}

/// Read the suite's selected theme without requiring it to exist.
///
/// A user theme in `~/.config/niruwm/themes/NAME.toml` wins over the built-in
/// palette, exactly as it does in NIRUWM and NIRUBAR. The background stays
/// black for the saver and locker; only the content colours follow the theme.
fn suite_palette_from(base: &Path) -> Option<palette::Palette> {
    let config = std::fs::read_to_string(base.join("niruwm/config.toml")).ok()?;
    let value: toml::Value = config.parse().ok()?;
    let name = value
        .get("theme")
        .and_then(|v| v.as_str())
        .unwrap_or("niru-noir");
    let file = base.join("niruwm/themes").join(format!("{name}.toml"));
    if !file.exists() {
        if let Some(appearance) = appearance_value(base) {
            let mut result = builtin_palette(name).unwrap_or_default();
            result.background = 0x000000;
            for (field, key) in [
                (&mut result.foreground, "foreground"),
                (&mut result.muted, "muted"),
                (&mut result.border, "border"),
                (&mut result.focus, "focus"),
            ] {
                if let Some(colour) =
                    appearance_colour(&appearance, key).and_then(|s| palette::parse_hex(&s))
                {
                    *field = colour;
                }
            }
            return Some(result);
        }
    }
    if let Ok(text) = std::fs::read_to_string(&file) {
        if let Ok(theme) = text.parse::<toml::Value>() {
            let mut result = builtin_palette(name).unwrap_or_default();
            result.background = 0x000000;
            let get = |field: &str, fallback: u32| {
                theme
                    .get(field)
                    .and_then(|v| v.as_str())
                    .and_then(palette::parse_hex)
                    .unwrap_or(fallback)
            };
            result.foreground = get("foreground", result.foreground);
            result.muted = get("muted", result.muted);
            result.border = get("border", result.border);
            result.focus = get("focus", result.focus);
            return Some(result);
        }
    }
    builtin_palette(name)
}

fn suite_base() -> std::path::PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        })
}

fn suite_palette() -> Option<palette::Palette> {
    suite_palette_from(&suite_base())
}

impl Default for Config {
    fn default() -> Self {
        Self {
            scene: Scene::HaxxrainCalm,
            shuffle: DEFAULT_SHUFFLE.to_vec(),
            photos_folder: DEFAULT_PHOTOS_FOLDER.to_string(),
            photos_seconds: 20,
            font_path: None,
            rune_font_path: None,
            quote_runes: true,
            font_size: 22.0,
            layout: Layout::Cava,
            visualizer: true,
            visual: crate::visual::Mode::Auto,
            spectrum_source: nirukit::retro::cava::Source::Auto,
            spectrum_smoothing: nirukit::retro::cava::Smoothing::Calm,
            quotes: crate::quotes::all(),
            clock_size: 88.0,
            idle_minutes: 15,
            lock_after_minutes: 15,
            dpms_off_minutes: 15,
            lock_timeout_minutes: 0,
            show_away_after_seconds: 60,
            dismiss_on_motion: false,
            show_media: true,
            reduced_motion: false,
            show_hostname: false,
            battery_saver: false,
            afkclock: crate::afkclock::Settings::default(),
            ready: nirukit::retro::ready::Settings::default(),
            follow_lock: false,
            palette: palette::Palette::default(),
        }
    }
}

/// `clock, photos, dark, ... or shuffle`
fn scene_names() -> String {
    or_list(Scene::ALL.iter())
}

/// The scenes a `shuffle` list may hold: all but `shuffle`.
fn shuffle_names() -> String {
    or_list(Scene::ALL.iter().filter(|s| **s != Scene::Shuffle))
}

fn or_list<'a>(scenes: impl Iterator<Item = &'a Scene>) -> String {
    let names: Vec<&str> = scenes.map(|s| s.as_str()).collect();
    let (last, rest) = names.split_last().expect("scenes");
    format!("{} or {last}", rest.join(", "))
}

/// `~/` expanded against `$HOME`.
pub fn expand_home(path: &str) -> std::path::PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(rest)
        }
        None if path == "~" => {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        }
        None => std::path::PathBuf::from(path),
    }
}

/// What `Config::load_checked` found wrong with screensaver.toml.
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    /// Keys with a value that cannot be used, each as
    /// `key = value: what is allowed`. Each such key uses its default.
    pub problems: Vec<String>,
    /// Keys NIRUSCREENSAVER does not know; they are ignored.
    pub ignored: Vec<String>,
}

/// Every top-level key of screensaver.toml.
const KNOWN_KEYS: &[&str] = &[
    "font_path",
    "scene",
    "shuffle",
    "photos_folder",
    "photos_seconds",
    "font_size",
    "layout",
    "visualizer",
    "visual",
    "spectrum_source",
    "spectrum_smoothing",
    "quotes",
    "rune_font_path",
    "quote_runes",
    "clock_size",
    "idle_minutes",
    "lock_after_minutes",
    "dpms_off_minutes",
    "lock_timeout_minutes",
    "show_away_after_seconds",
    "dismiss_on_motion",
    "show_media",
    "reduced_motion",
    "show_hostname",
    "battery_saver",
    "afkclock",
    "ready",
    "follow_lock",
    "palette",
];

const PALETTE_KEYS: &[&str] = &["background", "foreground", "muted", "border", "focus"];

/// A number, written with or without a decimal point.
fn number(x: &toml::Value) -> Option<f64> {
    x.as_float().or_else(|| x.as_integer().map(|n| n as f64))
}

/// A value as it is written in the file, shortened for a message.
fn shown(x: &toml::Value) -> String {
    let text = x.to_string().replace('\n', " ");
    if text.chars().count() > 60 {
        format!("{}...", text.chars().take(57).collect::<String>())
    } else {
        text
    }
}

#[derive(Default)]
struct Check {
    problems: Vec<String>,
    ignored: Vec<String>,
}

impl Check {
    fn bad(&mut self, key: &str, value: &toml::Value, allowed: &str) {
        self.problems
            .push(format!("{key} = {}: {allowed}", shown(value)));
    }

    fn string<'a>(&mut self, v: &'a toml::Value, key: &str) -> Option<&'a str> {
        let x = v.get(key)?;
        let s = x.as_str();
        if s.is_none() {
            self.bad(key, x, "must be a string in quotes");
        }
        s
    }

    fn boolean(&mut self, v: &toml::Value, key: &str) -> Option<bool> {
        let x = v.get(key)?;
        let b = x.as_bool();
        if b.is_none() {
            self.bad(key, x, "must be true or false");
        }
        b
    }

    /// A whole number, 0 or more (larger values are capped at 100000).
    fn minutes(&mut self, v: &toml::Value, key: &str) -> Option<u32> {
        let x = v.get(key)?;
        let n = x.as_integer().filter(|n| *n >= 0);
        if n.is_none() {
            self.bad(key, x, "must be a whole number, 0 or more");
        }
        n.map(|n| n.min(100_000) as u32)
    }
}

/// The scene that looks like NIRULOCK's layout `layout`, if there is one.
/// NIRULOCK's default layout (`ascii-cava`) when it names none.
pub fn scene_for_lock(layout: Option<&str>) -> Option<Scene> {
    match layout.unwrap_or("ascii-cava").trim() {
        "ascii-cava" | "ascii" => Some(Scene::Ascii),
        "demo" => Some(Scene::C64),
        "hifi" => Some(Scene::Hifi),
        "board" => Some(Scene::Board),
        "noir" => Some(Scene::Noir),
        "haxxrain" => Some(Scene::Haxxrain),
        "haxxrain-calm" => Some(Scene::HaxxrainCalm),
        "afkclock" => Some(Scene::AfkClock),
        "ready" => Some(Scene::Ready),
        _ => None,
    }
}

impl Config {
    /// `follow_lock = true`: the lock's matching scene and its settings
    /// from `lock` (lock.toml's contents), else nothing changes. Bad values
    /// in lock.toml are NIRULOCK's to report; here they keep the defaults.
    pub fn follow(&mut self, lock: &toml::Value) {
        if !self.follow_lock {
            return;
        }
        let layout = lock.get("layout").and_then(toml::Value::as_str);
        let Some(scene) = scene_for_lock(layout) else {
            return;
        };
        self.scene = scene;
        if scene == Scene::AfkClock {
            self.afkclock = crate::afkclock::Settings::from_value(lock).0;
        }
        if scene == Scene::Ready {
            self.ready = nirukit::retro::ready::Settings::from_value(lock).0;
        }
    }

    /// [`Config::follow`] with NIRULOCK's lock.toml beside this file (an
    /// empty one when it is missing or unreadable: the lock's defaults).
    pub fn follow_the_lock(&mut self) {
        if !self.follow_lock {
            return;
        }
        let path = config_file().with_file_name("lock.toml");
        let lock = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| text.parse::<toml::Value>().ok())
            .unwrap_or_else(|| toml::Value::Table(Default::default()));
        self.follow(&lock);
    }
}

pub fn config_file() -> std::path::PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        });
    base.join("niruui").join(DEFAULT_PATH)
}

impl Config {
    /// The configuration at a HiDPI scale (`nirukit::look::scale`): the
    /// text grows with it; at 1 nothing changes.
    pub fn scaled(mut self, scale: f32) -> Self {
        if (scale - 1.0).abs() < 0.001 {
            return self;
        }
        self.font_size = (self.font_size * scale).clamp(8.0, 400.0);
        self.clock_size = (self.clock_size * scale).clamp(8.0, 800.0);
        self
    }

    /// The settings for the screensaver. A bad value never stops it: each
    /// bad key falls back to its default, the other keys apply, and every
    /// problem is said on stderr. An unreadable file or broken TOML gives
    /// all defaults.
    pub fn load() -> Result<Self> {
        let (cfg, report) = Self::load_checked();
        let path = config_file();
        for problem in &report.problems {
            eprintln!(
                "niruscreensaver: {}: {problem}; using the default",
                path.display()
            );
        }
        Ok(cfg)
    }

    /// The settings and what is wrong with the file, for `--config`.
    pub fn load_checked() -> (Self, Report) {
        let path = config_file();
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let empty = toml::Value::Table(Default::default());
                return Self::checked(&empty, suite_palette());
            }
            Err(e) => {
                return (
                    Self::default(),
                    Report {
                        problems: vec![format!("cannot be read ({e}); every key")],
                        ignored: Vec::new(),
                    },
                )
            }
        };
        match text.parse::<toml::Value>() {
            Ok(value) => Self::checked(&value, suite_palette()),
            Err(e) => (
                Self::default(),
                Report {
                    problems: vec![format!(
                        "is not valid TOML ({}); every key",
                        e.to_string().trim().replace('\n', " ")
                    )],
                    ignored: Vec::new(),
                },
            ),
        }
    }

    #[cfg(test)]
    fn from_value(v: &toml::Value) -> Result<Self> {
        Self::first_problem(Self::checked(v, None))
    }

    /// Check a whole settings file as it would be loaded: the first bad
    /// value is the error.
    pub fn check_text(text: &str) -> Result<Self> {
        let value: toml::Value = text.parse().map_err(|e| format!("{e}"))?;
        Self::first_problem(Self::checked(&value, None))
    }

    fn first_problem((cfg, report): (Self, Report)) -> Result<Self> {
        match report.problems.into_iter().next() {
            Some(problem) => Err(problem.into()),
            None => Ok(cfg),
        }
    }

    /// Read every key of a parsed file. A key whose value is wrong keeps its
    /// default and is reported with its value and what is allowed; unknown
    /// keys are ignored and listed.
    fn checked(v: &toml::Value, suite: Option<palette::Palette>) -> (Self, Report) {
        let mut cfg = Self::default();
        let mut check = Check::default();
        if let Some(suite) = suite {
            cfg.palette = suite;
        }
        if let Some(table) = v.as_table() {
            for key in table.keys() {
                if !KNOWN_KEYS.contains(&key.as_str()) {
                    check.ignored.push(key.clone());
                }
            }
        }
        if let Some(t) = check.string(v, "font_path") {
            cfg.font_path = Some(t.to_string());
        }
        if let Some(x) = v.get("scene") {
            match x.as_str().and_then(Scene::parse) {
                Some(scene) => cfg.scene = scene,
                None => check.bad("scene", x, &format!("must be {}", scene_names())),
            }
        }
        if let Some(list) = v.get("shuffle") {
            let items = list.as_array().and_then(|items| {
                items
                    .iter()
                    .map(|x| {
                        x.as_str()
                            .and_then(Scene::parse)
                            .filter(|s| *s != Scene::Shuffle)
                    })
                    .collect::<Option<Vec<_>>>()
            });
            let mut unique = Vec::new();
            for scene in items.iter().flatten() {
                if !unique.contains(scene) {
                    unique.push(*scene);
                }
            }
            if unique.is_empty() {
                check.bad(
                    "shuffle",
                    list,
                    &format!("must be a list of one or more of {}", shuffle_names()),
                );
            } else {
                cfg.shuffle = unique;
            }
        }
        if let Some(folder) = v.get("photos_folder") {
            match folder.as_str().filter(|f| !f.trim().is_empty()) {
                Some(f) => cfg.photos_folder = f.to_string(),
                None => check.bad("photos_folder", folder, "must be a path in quotes"),
            }
        }
        if let Some(n) = v.get("photos_seconds") {
            match n.as_integer().filter(|n| (5..=3600).contains(n)) {
                Some(s) => cfg.photos_seconds = s as u32,
                None => check.bad("photos_seconds", n, "must be a whole number from 5 to 3600"),
            }
        }
        let mut font_size_set = false;
        if let Some(x) = v.get("font_size") {
            match number(x).filter(|n| (8.0..=400.0).contains(n)) {
                Some(n) => {
                    cfg.font_size = n as f32;
                    font_size_set = true;
                }
                None => check.bad("font_size", x, "must be a number from 8 to 400"),
            }
        }
        if let Some(x) = v.get("layout") {
            match x.as_str().and_then(Layout::parse) {
                Some(layout) => cfg.layout = layout,
                None => check.bad(
                    "layout",
                    x,
                    "must be minimal, terminal, runic, corner or cava",
                ),
            }
        }
        if let Some(enabled) = check.boolean(v, "visualizer") {
            cfg.visualizer = enabled;
            if !enabled {
                cfg.visual = crate::visual::Mode::None;
            }
        }
        if let Some(x) = v.get("visual") {
            match x.as_str().and_then(crate::visual::Mode::parse) {
                Some(mode) => cfg.visual = mode,
                None => check.bad("visual", x, "must be auto, music, cava, quotes or none"),
            }
        }
        if let Some(x) = v.get("spectrum_source") {
            match x.as_str().and_then(nirukit::retro::cava::Source::parse) {
                Some(source) => cfg.spectrum_source = source,
                None => check.bad("spectrum_source", x, "must be auto, niruauvi or cava"),
            }
        }
        if let Some(x) = v.get("spectrum_smoothing") {
            match x.as_str().and_then(nirukit::retro::cava::Smoothing::parse) {
                Some(m) => cfg.spectrum_smoothing = m,
                None => check.bad("spectrum_smoothing", x, "must be calm, balanced or direct"),
            }
        }
        if let Some(quotes) = v.get("quotes") {
            match crate::quotes::patterns(quotes) {
                Ok(patterns) => cfg.quotes = patterns,
                Err(e) => check.bad("quotes", quotes, &e.to_string()),
            }
        }
        if let Some(t) = check.string(v, "rune_font_path") {
            cfg.rune_font_path = Some(t.to_string());
        }
        if let Some(enabled) = check.boolean(v, "quote_runes") {
            cfg.quote_runes = enabled;
        }
        if let Some(x) = v.get("clock_size") {
            match number(x).filter(|n| (8.0..=800.0).contains(n)) {
                Some(n) => cfg.clock_size = n as f32,
                None => check.bad("clock_size", x, "must be a number from 8 to 800"),
            }
        }
        if let Some(n) = check.minutes(v, "idle_minutes") {
            cfg.idle_minutes = n;
        }
        if let Some(n) = check.minutes(v, "lock_after_minutes") {
            cfg.lock_after_minutes = n;
        }
        if let Some(n) = check.minutes(v, "dpms_off_minutes") {
            cfg.dpms_off_minutes = n;
        }
        if let Some(n) = check.minutes(v, "lock_timeout_minutes") {
            cfg.lock_timeout_minutes = n;
        }
        if let Some(n) = check.minutes(v, "show_away_after_seconds") {
            cfg.show_away_after_seconds = n;
        }
        if let Some(enabled) = check.boolean(v, "dismiss_on_motion") {
            cfg.dismiss_on_motion = enabled;
        }
        if let Some(enabled) = check.boolean(v, "show_media") {
            cfg.show_media = enabled;
        }
        if let Some(enabled) = check.boolean(v, "reduced_motion") {
            cfg.reduced_motion = enabled;
        }
        if let Some(enabled) = check.boolean(v, "show_hostname") {
            cfg.show_hostname = enabled;
        }
        if let Some(enabled) = check.boolean(v, "battery_saver") {
            cfg.battery_saver = enabled;
        }
        if let Some(enabled) = check.boolean(v, "follow_lock") {
            cfg.follow_lock = enabled;
        }
        let (afkclock, problems) = crate::afkclock::Settings::from_value(v);
        cfg.afkclock = afkclock;
        check.problems.extend(problems);
        let (ready, problems) = nirukit::retro::ready::Settings::from_value(v);
        cfg.ready = ready;
        check.problems.extend(problems);
        if let Some(x) = v.get("palette") {
            match x.as_table() {
                Some(t) => {
                    let mut p = cfg.palette.clone();
                    for (name, slot) in [
                        ("background", &mut p.background),
                        ("foreground", &mut p.foreground),
                        ("muted", &mut p.muted),
                        ("border", &mut p.border),
                        ("focus", &mut p.focus),
                    ] {
                        let Some(value) = t.get(name) else {
                            continue;
                        };
                        match value.as_str().and_then(palette::parse_hex) {
                            Some(c) => *slot = c,
                            None => check.bad(
                                &format!("palette.{name}"),
                                value,
                                "must be a colour like \"e5e5e5\" or \"#e5e5e5\"",
                            ),
                        }
                    }
                    cfg.palette = p;
                    for key in t.keys() {
                        if !PALETTE_KEYS.contains(&key.as_str()) {
                            check.ignored.push(format!("palette.{key}"));
                        }
                    }
                }
                None => check.bad("palette", x, "must be a table ([palette])"),
            }
        }
        if let Some(appearance) = appearance_value(&suite_base()) {
            if !font_size_set {
                if let Some(size) = appearance
                    .get("font")
                    .and_then(|font| font.get("size"))
                    .and_then(number)
                    .filter(|n| (8.0..=400.0).contains(n))
                {
                    cfg.font_size = size as f32;
                }
            }
            if cfg.font_path.is_none() {
                if let Some(path) = appearance
                    .get("font")
                    .and_then(|font| font.get("path"))
                    .and_then(|path| path.as_str())
                {
                    cfg.font_path = Some(path.to_string());
                }
            }
        }
        (
            cfg,
            Report {
                problems: check.problems,
                ignored: check.ignored,
            },
        )
    }

    pub fn describe(&self) -> String {
        format!(
            "config: {}\nidle after: {} min\nlock {} min later\ndisplay off: {} min after locking\nlegacy lock_timeout_minutes: {} (ignored)\naway text after: {} s\nclock size: {}\nfont: {}\nlayout: {}\nvisualizer: {}\nvisual: {}\nquotes: {}\nrune font: {}\nquote runes: {}\ndismiss on motion: {}\nshow media: {}\nreduced motion: {}\nshow hostname: {}\nbattery saver: {}\nfollow lock: {}\nscene: {}\nshuffle: {}\nphotos folder: {}\nphotos seconds: {}",
            config_file().display(),
            self.idle_minutes,
            self.lock_after_minutes,
            if self.dpms_off_minutes == 0 {
                "never".to_string()
            } else {
                self.dpms_off_minutes.to_string()
            },
            self.lock_timeout_minutes,
            self.show_away_after_seconds,
            self.clock_size,
            self.font_path.as_deref().unwrap_or("auto"),
            self.layout.as_str(),
            if self.visualizer { "on" } else { "off" },
            self.visual.as_str(),
            self.quotes.join(", "),
            self.rune_font_path.as_deref().unwrap_or("auto"),
            if self.quote_runes { "on" } else { "off" },
            if self.dismiss_on_motion { "on" } else { "off" },
            if self.show_media { "on" } else { "off" },
            if self.reduced_motion { "on" } else { "off" },
            if self.show_hostname { "on" } else { "off" },
            if self.battery_saver { "on" } else { "off" },
            if self.follow_lock { "on" } else { "off" },
            self.scene.as_str(),
            self.shuffle
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            self.photos_folder,
            self.photos_seconds,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_layouts_with_a_scene() {
        assert_eq!(scene_for_lock(None), Some(Scene::Ascii));
        assert_eq!(scene_for_lock(Some("ascii-cava")), Some(Scene::Ascii));
        assert_eq!(scene_for_lock(Some("demo")), Some(Scene::C64));
        for name in [
            "hifi",
            "board",
            "noir",
            "haxxrain",
            "haxxrain-calm",
            "afkclock",
        ] {
            assert_eq!(scene_for_lock(Some(name)).map(Scene::as_str), Some(name));
        }
        for name in [
            "cava", "minimal", "bbs", "hacker", "jussi", "satie", "attract",
        ] {
            assert_eq!(scene_for_lock(Some(name)), None, "{name}");
        }
    }

    #[test]
    fn follow_lock_takes_the_lock_scene_and_its_settings() {
        let lock: toml::Value =
            "layout = \"afkclock\"\n[afkclock]\nstyle = \"amber\"\nafk = false\n"
                .parse()
                .unwrap();
        let mut off = Config::default();
        off.follow(&lock);
        assert_eq!(off.scene, Config::default().scene);
        let v: toml::Value = "follow_lock = true\nscene = \"dark\"\n".parse().unwrap();
        let mut on = Config::from_value(&v).unwrap();
        assert!(on.follow_lock);
        on.follow(&lock);
        assert_eq!(on.scene, Scene::AfkClock);
        assert_eq!(on.afkclock.style, crate::afkclock::Style::Amber);
        assert!(!on.afkclock.afk);
        let mut none = Config::from_value(&v).unwrap();
        none.follow(&"layout = \"bbs\"\n".parse().unwrap());
        assert_eq!(none.scene, Scene::Dark);
        let mut ready = Config::from_value(&v).unwrap();
        ready.follow(
            &"layout = \"ready\"\n[ready]\npalette = \"amber\"\ncrt = \"off\"\n"
                .parse()
                .unwrap(),
        );
        assert_eq!(ready.scene, Scene::Ready);
        assert_eq!(ready.ready.palette, nirukit::retro::ready::Colours::Amber);
        assert_eq!(ready.ready.crt, nirukit::retro::ready::Crt::Off);
    }

    #[test]
    fn spectrum_smoothing_defaults_to_calm_and_is_checked() {
        use nirukit::retro::cava::Smoothing;
        assert_eq!(
            Config::check_text("").unwrap().spectrum_smoothing,
            Smoothing::Calm
        );
        let c = Config::check_text("spectrum_smoothing = \"balanced\"").unwrap();
        assert_eq!(c.spectrum_smoothing, Smoothing::Balanced);
        let c = Config::check_text("spectrum_smoothing = \"DIRECT\"").unwrap();
        assert_eq!(c.spectrum_smoothing, Smoothing::Direct);
        assert!(Config::check_text("spectrum_smoothing = \"jumpy\"").is_err());
    }

    #[test]
    fn scenes_parse_and_shuffle_is_checked() {
        let c = Config::check_text("").unwrap();
        assert_eq!(c.scene, Scene::HaxxrainCalm);
        assert_eq!(c.shuffle, DEFAULT_SHUFFLE.to_vec());
        let c =
            Config::check_text("scene = \"DARK_SID\"\nshuffle = [\"dark\", \"dark\", \"photos\"]")
                .unwrap();
        assert_eq!(c.scene, Scene::DarkSid);
        assert_eq!(c.shuffle, vec![Scene::Dark, Scene::Photos]);
        for bad in [
            "scene = \"aurora\"",
            "shuffle = []",
            "shuffle = [\"shuffle\"]",
            "photos_seconds = 2",
            "photos_folder = \"\"",
        ] {
            assert!(Config::check_text(bad).is_err(), "{bad}");
        }
        for scene in Scene::ALL {
            assert_eq!(Scene::parse(scene.as_str()), Some(scene));
        }
    }

    #[test]
    fn demo_is_a_scene_and_a_shuffle_candidate_but_not_a_default() {
        assert_eq!(Scene::parse("Demo"), Some(Scene::Demo));
        assert!(Scene::ALL.contains(&Scene::Demo));
        assert!(!DEFAULT_SHUFFLE.contains(&Scene::Demo));
        let c = Config::check_text("scene = \"demo\"\nshuffle = [\"dark\", \"demo\"]").unwrap();
        assert_eq!(c.scene, Scene::Demo);
        assert_eq!(c.shuffle, vec![Scene::Dark, Scene::Demo]);
        let e = Config::check_text("shuffle = [\"aurora\"]")
            .unwrap_err()
            .to_string();
        assert_eq!(
            e,
            "shuffle = [\"aurora\"]: must be a list of one or more of clock, photos, dark, dark-sid, ascii, ascii-sid, demo, c64, c64-sid, hifi, board, noir, haxxrain, haxxrain-calm, afkclock or ready"
        );
        let e = Config::check_text("scene = \"aurora\"")
            .unwrap_err()
            .to_string();
        assert!(
            e.ends_with("ascii-sid, demo, c64, c64-sid, hifi, board, noir, haxxrain, haxxrain-calm, afkclock, ready or shuffle"),
            "{e}"
        );
        assert!(Scene::Demo.description().contains("NIRUDEMO"));
        assert!(Scene::DarkSid.description().contains("NIRUX music"));
    }

    #[test]
    fn c64_and_c64_sid_are_scenes_and_shuffle_candidates_but_not_defaults() {
        assert_eq!(Scene::parse("C64"), Some(Scene::C64));
        assert_eq!(Scene::parse("c64_sid"), Some(Scene::C64Sid));
        assert!(!DEFAULT_SHUFFLE.contains(&Scene::C64));
        let c = Config::check_text("scene = \"c64-sid\"\nshuffle = [\"c64\", \"dark\"]").unwrap();
        assert_eq!(c.scene, Scene::C64Sid);
        assert_eq!(c.shuffle, vec![Scene::C64, Scene::Dark]);
        assert!(Scene::C64.description().contains("silent"));
        assert!(Scene::C64Sid.description().contains("NIRUX music"));
    }

    #[test]
    fn defaults_match_the_request() {
        let c = Config::default();
        assert_eq!(c.layout, Layout::Cava);
        assert!(c.visualizer);
        assert_eq!(c.idle_minutes, 15);
        assert_eq!(c.lock_after_minutes, 15);
        assert_eq!(c.dpms_off_minutes, 15);
    }

    #[test]
    fn partial_file_keeps_defaults() {
        let v: toml::Value = "idle_minutes = 5".parse().unwrap();
        let c = Config::from_value(&v).unwrap();
        assert_eq!(c.layout, Layout::Cava);
        assert!(c.visualizer);
        assert_eq!(c.idle_minutes, 5);
        assert_eq!(c.dpms_off_minutes, 15);
    }

    #[test]
    fn motion_dismissal_is_opt_in() {
        assert!(!Config::default().dismiss_on_motion);
        let v: toml::Value = "dismiss_on_motion = true".parse().unwrap();
        assert!(Config::from_value(&v).unwrap().dismiss_on_motion);
    }

    #[test]
    fn media_line_is_on_by_default_and_can_be_hidden() {
        assert!(Config::default().show_media);
        let v: toml::Value = "show_media = false".parse().unwrap();
        assert!(!Config::from_value(&v).unwrap().show_media);
    }

    #[test]
    fn reduced_motion_is_opt_in() {
        assert!(!Config::default().reduced_motion);
        let v: toml::Value = "reduced_motion = true".parse().unwrap();
        assert!(Config::from_value(&v).unwrap().reduced_motion);
    }

    #[test]
    fn visual_defaults_to_auto_and_follows_the_old_switch() {
        use crate::visual::Mode;
        assert_eq!(Config::default().visual, Mode::Auto);
        let c = |text: &str| Config::from_value(&text.parse().unwrap());
        assert_eq!(c("visual = \"cava\"").unwrap().visual, Mode::Cava);
        assert_eq!(c("visual = \"quotes\"").unwrap().visual, Mode::Quotes);
        assert_eq!(c("visual = \"none\"").unwrap().visual, Mode::None);
        assert_eq!(c("visualizer = false").unwrap().visual, Mode::None);
        assert_eq!(c("visualizer = true").unwrap().visual, Mode::Auto);
        // An explicit visual wins over the old switch.
        let both = c("visualizer = false\nvisual = \"quotes\"").unwrap();
        assert_eq!(both.visual, Mode::Quotes);
        assert!(c("visual = \"loud\"").is_err());
    }

    #[test]
    fn quotes_selects_collections_by_pattern() {
        let c = |text: &str| Config::from_value(&text.parse().unwrap());
        assert_eq!(Config::default().quotes, ["*"]);
        assert_eq!(c("").unwrap().quotes, ["*"]);
        assert_eq!(c("quotes = \"stoic-*\"").unwrap().quotes, ["stoic-*"]);
        assert_eq!(
            c("quotes = [\"havamal-sv\", \"stoic-sv\"]").unwrap().quotes,
            ["havamal-sv", "stoic-sv"]
        );
        assert!(c("quotes = true").is_err());
        assert!(Config::default().describe().contains("\nquotes: *\n"));
    }

    #[test]
    fn visualizer_can_be_turned_off() {
        let v: toml::Value = "visualizer = false".parse().unwrap();
        let c = Config::from_value(&v).unwrap();
        assert!(!c.visualizer);
    }

    #[test]
    fn layouts_parse_and_unknown_is_rejected() {
        assert_eq!(Layout::parse("minimal"), Some(Layout::Minimal));
        assert_eq!(Layout::parse("TERMINAL"), Some(Layout::Terminal));
        assert_eq!(Layout::parse("runic"), Some(Layout::Runic));
        assert_eq!(Layout::parse("corner"), Some(Layout::Corner));
        assert_eq!(Layout::parse("CAVA"), Some(Layout::Cava));
        assert!(Layout::parse("noir-ish").is_none());
    }

    #[test]
    fn palette_overrides() {
        let v: toml::Value = "[palette]\nbackground = \"101010\"".parse().unwrap();
        let c = Config::from_value(&v).unwrap();
        assert_eq!(c.palette.background, 0x101010);
        assert_eq!(c.palette.foreground, 0xe5e5e5);
    }

    #[test]
    fn suite_theme_supplies_content_colours_but_never_the_background() {
        let dir = std::env::temp_dir().join(format!("saver-suite-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("niruwm/themes")).unwrap();
        std::fs::write(dir.join("niruwm/config.toml"), "theme = \"niru-nord\"\n").unwrap();
        let p = suite_palette_from(&dir).expect("built-in suite theme");
        assert_eq!(p.background, 0x000000, "the saver must stay opaque");
        assert_eq!(p.foreground, 0xeceff4);
        assert_eq!(p.focus, 0x88c0d0);
        std::fs::write(
            dir.join("niruwm/themes/niru-nord.toml"),
            "foreground = \"010203\"\nfocus = \"040506\"\n",
        )
        .unwrap();
        let p = suite_palette_from(&dir).expect("user suite theme");
        assert_eq!(p.foreground, 0x010203);
        assert_eq!(p.focus, 0x040506);
        assert_eq!(p.background, 0x000000);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hifi_board_and_noir_are_scenes() {
        for (name, scene) in [
            ("hifi", Scene::Hifi),
            ("Board", Scene::Board),
            (" noir ", Scene::Noir),
        ] {
            assert_eq!(Scene::parse(name), Some(scene));
            assert_eq!(Scene::parse(scene.as_str()), Some(scene));
            assert!(Scene::ALL.contains(&scene));
            assert!(!DEFAULT_SHUFFLE.contains(&scene));
            assert!(!scene.description().is_empty());
        }
        let c = Config::check_text("scene = \"board\"\nshuffle = [\"hifi\", \"noir\"]").unwrap();
        assert_eq!(c.scene, Scene::Board);
        assert_eq!(c.shuffle, vec![Scene::Hifi, Scene::Noir]);
    }

    #[test]
    fn battery_saver_is_opt_in() {
        assert!(!Config::default().battery_saver);
        assert!(!Config::check_text("").unwrap().battery_saver);
        assert!(
            Config::check_text("battery_saver = true")
                .unwrap()
                .battery_saver
        );
        assert!(
            !Config::check_text("battery_saver = false")
                .unwrap()
                .battery_saver
        );
        // A value that is not a boolean is reported; the default applies.
        assert!(Config::check_text("battery_saver = \"yes\"").is_err());
        assert!(Config::default()
            .describe()
            .contains("\nbattery saver: off\n"));
    }

    #[test]
    fn hostname_is_hidden_unless_asked_for() {
        assert!(!Config::default().show_hostname);
        let v: toml::Value = "show_hostname = true".parse().unwrap();
        assert!(Config::from_value(&v).unwrap().show_hostname);
    }

    #[test]
    fn quote_runes_is_on_unless_turned_off() {
        assert!(Config::default().quote_runes);
        let v: toml::Value = "quote_runes = false".parse().unwrap();
        assert!(!Config::from_value(&v).unwrap().quote_runes);
    }

    fn report(text: &str) -> (Config, Report) {
        Config::checked(&text.parse().unwrap(), None)
    }

    #[test]
    fn a_bad_value_names_key_value_and_what_is_allowed_and_only_it_falls_back() {
        let (cfg, r) = report("scene = \"aurora\"\nclock_size = 100.0\nidle_minutes = \"ten\"");
        assert_eq!(r.problems.len(), 2, "{r:?}");
        assert!(
            r.problems[0].starts_with("scene = \"aurora\": must be "),
            "{r:?}"
        );
        assert_eq!(
            r.problems[1],
            "idle_minutes = \"ten\": must be a whole number, 0 or more"
        );
        let (d, _) = report("");
        assert_eq!(cfg.scene, d.scene);
        assert_eq!(cfg.idle_minutes, d.idle_minutes);
        assert_eq!(cfg.clock_size, 100.0, "the good key applies");
    }

    #[test]
    fn unknown_keys_are_ignored_and_listed() {
        let (_, r) = report("scnee = \"dark\"\n[palette]\nglow = \"ffffff\"");
        assert!(r.problems.is_empty(), "{r:?}");
        assert_eq!(r.ignored, ["scnee", "palette.glow"]);
    }

    #[test]
    fn the_example_config_has_no_problems() {
        let (_, r) = report(include_str!("../config.example.toml"));
        assert_eq!(r, Report::default());
    }
}
