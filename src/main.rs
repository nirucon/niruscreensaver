//! Niruscreensaver: a dark idle screen with a clock.
//!
//! It draws the current time (and, with `show_hostname`, the hostname) and, once idle, how long the
//! machine has been away. A key press or button press dismisses it.
//!
//! By default it does nothing on its own: NIRUWM starts it after the idle
//! timeout. Run it directly to see it:
//!
//! ```text
//! niruscreensaver               show it now, on every monitor
//! niruscreensaver --preview     preview it on the focused monitor
//! niruscreensaver --config      print the effective configuration
//! niruscreensaver --list        the scenes, which one is chosen
//! niruscreensaver --set K V     change a setting in screensaver.toml
//! ```

mod afkclock;
mod config;
mod core;
mod editor;
mod images;
mod media;
mod runes;
mod scenes;
// The CAVA spectrum, the quote panel and collections, the palette, the
// pause-music player for `dark-sid` and `ascii-sid` (NIRUX's music, audio
// files, SID tunes) and the 8x8 pixel font are shared with NIRULOCK through
// NIRUKIT (feature `retro`).
use nirukit::pixfont;
use nirukit::retro::{audio, cava, music, palette, quotes, visual};

/// One error type for the whole program, so `?` works with X11, IO and
/// configuration errors alike.
#[derive(Debug)]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error(s)
    }
}

impl From<nirukit::retro::Error> for Error {
    fn from(e: nirukit::retro::Error) -> Self {
        Error(e.0)
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Error(s.to_string())
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error(e.to_string())
    }
}

impl From<x11rb::errors::ConnectError> for Error {
    fn from(e: x11rb::errors::ConnectError) -> Self {
        Error(format!("cannot connect to X11: {e}"))
    }
}

impl From<x11rb::errors::ConnectionError> for Error {
    fn from(e: x11rb::errors::ConnectionError) -> Self {
        Error(format!("X11 connection error: {e}"))
    }
}

impl From<x11rb::errors::ReplyOrIdError> for Error {
    fn from(e: x11rb::errors::ReplyOrIdError) -> Self {
        Error(format!("X11 request failed: {e}"))
    }
}

impl From<x11rb::errors::ReplyError> for Error {
    fn from(e: x11rb::errors::ReplyError) -> Self {
        Error(format!("X11 reply failed: {e}"))
    }
}

pub type Result<T> = std::result::Result<T, Error>;

use chrono::Local;
use std::time::{Duration, Instant};
use x11rb::{
    connection::{Connection, RequestConnection as _},
    protocol::{screensaver::ConnectionExt as _, xproto::*, Event},
};

/// Idle time in seconds, read from the X server's MIT-SCREEN-SAVER extension
/// when available, otherwise from the time since the program started.
///
/// MIT-SCREEN-SAVER is the only portable way to ask X11 how long the user has
/// been idle without polling input devices.
fn idle_via_extension(c: &x11rb::rust_connection::RustConnection, root: Window) -> Option<u64> {
    let ext = c
        .extension_information(x11rb::protocol::screensaver::X11_EXTENSION_NAME)
        .ok()??;
    let _ = ext;
    let info = c.screensaver_query_info(root).ok()?.reply().ok()?;
    Some(u64::from(info.ms_since_user_input) / 1000)
}

/// One full frame: the layout on every monitor, then the panels.
#[allow(clippy::too_many_arguments)]
fn draw(
    surface: &mut core::Surface,
    cfg: &config::Config,
    text: &mut core::TextRenderer,
    big: &mut core::TextRenderer,
    runic: &mut Runic,
    hostname: &str,
    idle: u64,
    visual: Option<&mut visual::Visual>,
    media: Option<&str>,
    metrics: &Metrics,
) -> Result<()> {
    surface.clear(cfg.palette.background)?;
    let mut panels = Vec::new();
    for area in surface.areas.clone() {
        let panel = draw_area(
            surface, cfg, text, big, runic, hostname, idle, media, metrics, area,
        )?;
        panels.extend(panel);
    }
    if let Some(visual) = visual {
        paint_panels(surface, visual, &cfg.palette, &panels)?;
    }
    surface.present()?;
    Ok(())
}

/// Paint the panel (spectrum or quote) into each rectangle. A rectangle of
/// the same size as one already painted is copied from it: the screens show
/// the same frame, and the panel is drawn once however many screens there are.
fn paint_panels(
    surface: &core::Surface,
    visual: &mut visual::Visual,
    pal: &palette::Palette,
    rects: &[(i16, i16, u16, u16)],
) -> Result<()> {
    let mut painted: Vec<(i16, i16, u16, u16)> = Vec::new();
    for &rect in rects {
        if let Some(from) = painted
            .iter()
            .find(|p| (p.2, p.3) == (rect.2, rect.3))
            .copied()
        {
            surface.c.copy_area(
                surface.back,
                surface.back,
                surface.gc,
                from.0,
                from.1,
                rect.0,
                rect.1,
                rect.2,
                rect.3,
            )?;
        } else {
            visual.paint(surface, pal, rect)?;
            painted.push(rect);
        }
    }
    Ok(())
}

/// The layout inside one monitor's area. Returns the panel's rectangle for
/// the CAVA layout, which `paint_panels` fills.
#[allow(clippy::too_many_arguments)]
fn draw_area(
    surface: &core::Surface,
    cfg: &config::Config,
    text: &mut core::TextRenderer,
    big: &mut core::TextRenderer,
    runic: &mut Runic,
    hostname: &str,
    idle: u64,
    media: Option<&str>,
    metrics: &Metrics,
    area: core::Area,
) -> Result<Option<(i16, i16, u16, u16)>> {
    let pal = &cfg.palette;
    let (ox, oy) = (i32::from(area.x), i32::from(area.y));
    let centre_x = (ox + i32::from(area.width) / 2) as i16;
    let line = text.line_height();
    let big_line = big.line_height();
    let width = i32::from(area.width);
    let height = i32::from(area.height);
    let left = |offset: i32| (ox + offset).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    let top = |offset: i32| (oy + offset).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    let mut panel = None;
    let show_away = idle >= u64::from(cfg.show_away_after_seconds);
    let away = core::away_text(idle);
    match cfg.layout {
        config::Layout::Minimal => {
            let clock_baseline = top(height / 2) - line;
            big.draw_centred(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                centre_x,
                clock_baseline,
                &core::clock_text(Local::now()),
                pal.foreground,
                pal.background,
            )?;
            let host_baseline = clock_baseline + big_line;
            text.draw_centred(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                centre_x,
                host_baseline,
                hostname,
                pal.muted,
                pal.background,
            )?;
            if show_away {
                text.draw_centred(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    centre_x,
                    host_baseline + line * 2,
                    &away,
                    pal.border.max(pal.focus),
                    pal.background,
                )?;
            }
        }
        config::Layout::Terminal => {
            let x = left((width / 10).max(24));
            let start = top((height / 3).max(i32::from(big_line) * 2));
            text.draw_left(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                x,
                start,
                &prompt_line(hostname, "idle"),
                pal.muted,
                pal.background,
            )?;
            big.draw_left(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                x,
                start + big_line * 2,
                &core::clock_text(Local::now()),
                pal.foreground,
                pal.background,
            )?;
            if show_away {
                text.draw_left(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    x,
                    start + big_line * 2 + line * 2,
                    &away,
                    pal.border.max(pal.focus),
                    pal.background,
                )?;
            }
        }
        config::Layout::Runic => {
            // A Hávamál stanza takes the upper part; the clock moves down.
            let shift = if runic.carving.is_some() { line * 3 } else { 0 };
            let clock_baseline = top(height / 2) - line + shift;
            if let Some(carving) = runic.carving.as_mut() {
                let above = if runic.ornament.is_some() { 5 } else { 2 };
                let bottom =
                    i32::from(clock_baseline) - metrics.clock_ascent - i32::from(line) * above;
                carving.draw(
                    surface,
                    centre_x,
                    oy + i32::from(line) * 2,
                    bottom,
                    width * 9 / 10,
                    idle / 60,
                    pal,
                )?;
            }
            if let Some(rune) = runic.ornament.as_mut() {
                rune.draw_centred(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    centre_x,
                    clock_baseline - line * 3,
                    "ᚠ  ᚢ  ᚦ  ᚨ  ᚱ  ᚲ  ᚷ  ᚹ",
                    pal.border.max(pal.focus),
                    pal.background,
                )?;
            }
            big.draw_centred(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                centre_x,
                clock_baseline,
                &core::clock_text(Local::now()),
                pal.foreground,
                pal.background,
            )?;
            let host_baseline = clock_baseline + big_line;
            text.draw_centred(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                centre_x,
                host_baseline,
                hostname,
                pal.muted,
                pal.background,
            )?;
            if show_away {
                text.draw_centred(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    centre_x,
                    host_baseline + line * 2,
                    &away,
                    pal.border.max(pal.focus),
                    pal.background,
                )?;
            }
        }
        config::Layout::Corner => {
            let margin = (width / 10).max(16);
            let left_x = left(margin);
            let right_x = left(width - margin);
            let top_y = top(margin + i32::from(big_line));
            let bottom_y = top(height - margin - i32::from(line));
            big.draw_left(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                left_x,
                top_y,
                &core::clock_text(Local::now()),
                pal.foreground,
                pal.background,
            )?;
            text.draw_left(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                left_x,
                bottom_y.saturating_sub(line * 2),
                hostname,
                pal.muted,
                pal.background,
            )?;
            if show_away {
                let away_width = text.width(&away);
                text.draw_left(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    right_x.saturating_sub(away_width),
                    bottom_y,
                    &away,
                    pal.border.max(pal.focus),
                    pal.background,
                )?;
            }
        }
        config::Layout::Cava => {
            let stack = stack_at(area, metrics, !hostname.is_empty(), cfg.show_media);
            let y = |v: i32| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            big.draw_centred(
                &surface.c,
                surface.gc,
                surface.back,
                surface.depth,
                centre_x,
                y(stack.clock),
                &core::clock_text(Local::now()),
                pal.foreground,
                pal.background,
            )?;
            if let Some(baseline) = stack.hostname {
                let host = fit(text, hostname, i32::from(stack.rect.2));
                text.draw_centred(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    centre_x,
                    y(baseline),
                    &host,
                    pal.muted,
                    pal.background,
                )?;
            }
            panel = Some(stack.rect);
            // The track and the away time have fixed rows, so neither moves
            // when the other comes or goes.
            if let Some(media) = media {
                let media = fit(text, media, i32::from(stack.rect.2));
                text.draw_centred(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    centre_x,
                    y(stack.media),
                    &media,
                    pal.muted,
                    pal.background,
                )?;
            }
            if show_away {
                text.draw_centred(
                    &surface.c,
                    surface.gc,
                    surface.back,
                    surface.depth,
                    centre_x,
                    y(stack.away),
                    &away,
                    pal.border.max(pal.focus),
                    pal.background,
                )?;
            }
        }
    }
    Ok(panel)
}

/// Shorten `value` with an ellipsis until it is at most `width` pixels wide.
fn fit(text: &core::TextRenderer, value: &str, width: i32) -> String {
    if i32::from(text.width(value)) <= width {
        return value.to_string();
    }
    let mut chars: Vec<char> = value.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>().trim_end().to_string() + "…";
        if i32::from(text.width(&candidate)) <= width {
            return candidate;
        }
    }
    String::new()
}

/// Vertical font metrics for the `cava` layout, measured once.
/// The `runic` layout's fonts: the ornament row's runes and the Hávamál
/// stanza (`quote_runes`).
struct Runic {
    ornament: Option<core::TextRenderer>,
    carving: Option<runes::Carving>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Metrics {
    line: i32,
    ascent: i32,
    descent: i32,
    /// The clock's inked height above and below the baseline.
    clock_ascent: i32,
    clock_descent: i32,
}

impl Metrics {
    fn new(text: &core::TextRenderer, big: &mut core::TextRenderer) -> Self {
        let ink = big.ink("0123456789-:");
        Self {
            line: i32::from(text.line_height()).max(1),
            ascent: i32::from(text.ascent()),
            descent: i32::from(text.descent()),
            clock_ascent: ink.map_or(i32::from(big.ascent()), |i| -i.1),
            clock_descent: ink.map_or(0, |i| i.3.max(0)),
        }
    }
}

/// The `cava` layout's column: baselines and the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stack {
    clock: i32,
    hostname: Option<i32>,
    rect: (i16, i16, u16, u16),
    media: i32,
    away: i32,
}

/// The widest spectrum not wider than `want` whose 48 bars and gaps fill it
/// exactly (the gap rule of `cava::paint`), so the guides end with the bars.
fn snap_spectrum(want: i32) -> i32 {
    const BARS: i32 = 48;
    let gap = |w: i32| if w >= 600 { 2 } else { 1 };
    let mut width = want.max(BARS);
    loop {
        let g = gap(width);
        let used = ((width - g * (BARS - 1)) / BARS).max(1) * BARS + g * (BARS - 1);
        if gap(used) == g || width <= BARS {
            return used;
        }
        width -= 1;
    }
}

/// Clock, hostname, panel, track and away time in one column, with a fixed
/// rhythm in line heights; the block's middle sits at 47 % of the screen
/// (the optical centre). Rows that come and go are reserved.
fn stack_in(width: i32, height: i32, m: &Metrics, hostname: bool, media: bool) -> Stack {
    let u = m.line as f32;
    let r = |v: f32| v.round() as i32;
    let margin = r(u * 1.5);
    let spec_w = snap_spectrum(
        ((width as f32 * 0.58) as i32)
            .clamp(320, 1100)
            .min(width - 2 * margin),
    );
    let mut spec_h = ((height as f32 * 0.17) as i32).clamp(96, 210);
    let place = |spec_h: i32| {
        let clock = m.clock_ascent;
        let mut cur = clock + m.clock_descent;
        let host = hostname.then(|| {
            let base = cur + r(u * 0.6) + m.ascent;
            cur = base + m.descent;
            base
        });
        let panel = cur + r(u * 1.4);
        // The track's row is reserved whenever it can be shown.
        let (media, away) = if media {
            let base = panel + spec_h + r(u * 1.0) + m.ascent;
            (base, base + r(u * 1.5))
        } else {
            let away = panel + spec_h + r(u * 1.6) + m.ascent;
            (away, away)
        };
        (clock, host, panel, media, away, away + m.descent)
    };
    let mut laid = place(spec_h);
    while laid.5 > height - 2 * margin && spec_h > 32 {
        spec_h -= 4;
        laid = place(spec_h);
    }
    let (clock, host, panel, media, away, block) = laid;
    let top = (r(height as f32 * 0.47) - block / 2).max(margin.min(height / 20));
    let clamp = |v: i32| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    Stack {
        clock: top + clock,
        hostname: host.map(|b| top + b),
        rect: (
            clamp(width / 2 - spec_w / 2),
            clamp(top + panel),
            spec_w.clamp(1, i32::from(u16::MAX)) as u16,
            spec_h.clamp(1, i32::from(u16::MAX)) as u16,
        ),
        media: top + media,
        away: top + away,
    }
}

/// The CAVA stack inside one monitor's area, in window coordinates.
fn stack_at(area: core::Area, m: &Metrics, hostname: bool, media: bool) -> Stack {
    let (ox, oy) = (i32::from(area.x), i32::from(area.y));
    let s = stack_in(
        i32::from(area.width),
        i32::from(area.height),
        m,
        hostname,
        media,
    );
    let clamp = |v: i32| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    Stack {
        clock: oy + s.clock,
        hostname: s.hostname.map(|b| oy + b),
        rect: (
            clamp(ox + i32::from(s.rect.0)),
            clamp(oy + i32::from(s.rect.1)),
            s.rect.2,
            s.rect.3,
        ),
        media: oy + s.media,
        away: oy + s.away,
    }
}

/// Repaint only the CAVA panel (spectrum or quote) between full frames.
fn draw_cava_frame(
    surface: &core::Surface,
    cfg: &config::Config,
    visual: &mut Option<visual::Visual>,
    metrics: &Metrics,
    hostname: bool,
) -> Result<()> {
    if cfg.layout != config::Layout::Cava {
        return Ok(());
    }
    let Some(visual) = visual.as_mut() else {
        return Ok(());
    };
    let rects: Vec<_> = surface
        .areas
        .iter()
        .map(|area| stack_at(*area, metrics, hostname, cfg.show_media).rect)
        .collect();
    paint_panels(surface, visual, &cfg.palette, &rects)?;
    for (x, y, width, height) in rects {
        surface.present_rect(x, y, width, height)?;
    }
    Ok(())
}

/// Run the screensaver until a key or button dismisses it.
///
/// Wait for X input, the CAVA silence wake-up, the panel's detector/loader
/// wake-up or the next visible clock/away/quote deadline, never a polling
/// tick. The panel is repainted with each CAVA frame only while the display is on and
/// the spectrum has sound (see `cava::PowerGate`) or a fade runs.
pub fn run(cfg: config::Config, coverage: core::Coverage) -> Result<()> {
    nirukit::retro::cava::set_source(cfg.spectrum_source);
    nirukit::retro::cava::set_smoothing(cfg.spectrum_smoothing);
    let mut surface = core::Surface::new("NIRUSCREENSAVER", coverage)?;
    // HiDPI: NIRU_UI_SCALE, ui_scale or Xft.dpi, as every NIRUKIT app.
    let cfg = cfg.scaled(nirukit::look::detect_scale(&surface.c, surface.screen_num));
    let font = core::find_font(cfg.font_path.as_deref());
    if font.is_empty() {
        return Err("no monospace font found; set font_path in the config".into());
    }
    let setup = surface.c.setup().clone();
    let mut text = core::TextRenderer::new(&font, cfg.font_size, &setup)?;
    let mut big = text.at_size(cfg.clock_size);
    let metrics = Metrics::new(&text, &mut big);
    // Nirufont Sans for the `cava` layout's quotes and the runic stanzas'
    // Latin lines. Without Nirufont, or with a `font_path` the user chose,
    // they stay in the theme font as before.
    let wants_sans = cfg.font_path.is_none()
        && match cfg.layout {
            config::Layout::Cava => cfg.visual != visual::Mode::None,
            config::Layout::Runic => cfg.quote_runes,
            _ => false,
        };
    let sans = wants_sans
        .then(core::find_sans_font)
        .flatten()
        .and_then(|font| core::TextRenderer::new(&font, cfg.font_size, &setup).ok())
        .filter(|sans| "ÅÄÖåäöAz".chars().all(|c| sans.has_glyph(c)));
    let runic_layout = cfg.layout == config::Layout::Runic;
    // The stanzas are carved only in Nirufont Elderfuthark Carved (and only
    // when it holds every rune the transliteration writes); else their
    // Latin text shows alone, in the larger size.
    let carving = (runic_layout && cfg.quote_runes).then(|| {
        let carved = core::find_carved_font().and_then(|font| {
            core::TextRenderer::new(
                &font,
                (cfg.font_size * 1.6).min(cfg.clock_size * 0.5),
                &setup,
            )
            .ok()
        });
        let size = if carved.is_some() {
            (cfg.font_size * 0.85).max(8.0)
        } else {
            cfg.font_size
        };
        let latin = sans.as_ref().unwrap_or(&text).at_size(size);
        runes::Carving::new(runes::Stanzas::new(&cfg.quotes), carved, latin)
    });
    let ornament = (runic_layout && carving.as_ref().is_none_or(|c| c.carved.is_none()))
        .then(|| core::find_rune_font(cfg.rune_font_path.as_deref()))
        .flatten()
        .map(|font| {
            core::TextRenderer::new(
                &font,
                (cfg.font_size * 2.2).min(cfg.clock_size * 0.6),
                &setup,
            )
        })
        .transpose()?;
    let mut runic = Runic { ornament, carving };
    let hostname = if cfg.show_hostname {
        core::hostname()
    } else {
        String::new()
    };
    // The quote collections and the audio detector are read on their own threads.
    let mut visual =
        (cfg.layout == config::Layout::Cava && cfg.visual != visual::Mode::None).then(|| {
            visual::Visual::new(
                cfg.visual,
                !cfg.reduced_motion,
                sans.as_ref().unwrap_or(&text),
                cfg.font_size,
                "niruscreensaver",
                &cfg.quotes,
            )
        });
    // The display power is only needed to pause the panel.
    let mut power = visual.as_ref().map(|_| cava::DisplayPower::new(&surface.c));
    let trace = std::env::var_os("NIRUSCREENSAVER_TRACE").is_some();
    if let (Some(power), Some(visual)) = (power.as_ref(), visual.as_mut()) {
        if trace {
            eprintln!("niruscreensaver: display power: {}", power.mode());
        }
        visual.set_display(power.on());
    }
    // Where the pointer was when the saver appeared, for dismiss_on_motion.
    let origin = cfg
        .dismiss_on_motion
        .then(|| {
            let root = surface.c.setup().roots[surface.screen_num].root;
            surface.c.query_pointer(root).ok()?.reply().ok()
        })
        .flatten()
        .map(|p| (p.root_x, p.root_y));
    // The playing track under the spectrum, followed only while it is live.
    let mut media = (visual.is_some() && cfg.show_media).then(media::Media::new);
    let started = Instant::now();
    // The first frame fades in from black unless reduced motion is asked for.
    let mut fade = (!cfg.reduced_motion).then(Instant::now);
    let mut faded = cfg.clone();
    let mut next_full = Instant::now();
    let mut pending: Option<Event> = None;
    loop {
        let root = surface.c.setup().roots[surface.screen_num].root;
        let mut display_change = None;
        let mut check_layout = false;
        // Drain x11rb's buffered events before blocking on its socket.
        while let Some(event) = match pending.take() {
            Some(event) => Some(event),
            None => surface.c.poll_for_event()?,
        } {
            if let Some(power) = power.as_mut() {
                let changed = match &event {
                    // Input is what wakes a display; check it at once.
                    Event::KeyPress(_) | Event::ButtonPress(_) | Event::MotionNotify(_) => {
                        power.input(&surface.c, Instant::now())
                    }
                    event => power.event(event),
                };
                display_change = changed.or(display_change);
            }
            match event {
                // Any key or click dismisses it. The grabs are released so the
                // session can be used normally afterwards.
                Event::KeyPress(_) | Event::ButtonPress(_) => {
                    wait_for_release(&surface)?;
                    surface.release_input()?;
                    return Ok(());
                }
                // Off by default: a bumped desk must not wake the screen.
                Event::MotionNotify(e)
                    if origin.is_some_and(|origin| moved_far(origin, (e.root_x, e.root_y))) =>
                {
                    surface.release_input()?;
                    return Ok(());
                }
                Event::Expose(_) => next_full = Instant::now(),
                // A resolution change or monitor hotplug changes the root
                // geometry or the monitors; the saver must not leave uncovered
                // pixels. Another window that is mapped, moved or restacked
                // (the window manager raises its bars on every arrange) may now
                // be above the saver. Both are checked once per batch of events.
                Event::RandrScreenChangeNotify(_)
                | Event::RandrNotify(_)
                | Event::ConfigureNotify(_)
                | Event::MapNotify(_)
                | Event::CirculateNotify(_) => check_layout = true,
                _ => {}
            }
        }
        if check_layout {
            if surface.resize()? {
                next_full = Instant::now();
            }
            surface.keep_on_top()?;
        }
        if let Some(on) = power
            .as_mut()
            .and_then(|power| power.poll(&surface.c, Instant::now()))
        {
            display_change = Some(on);
        }
        if let Some(on) = display_change {
            if trace {
                eprintln!("niruscreensaver: display {}", if on { "on" } else { "off" });
            }
            // Off stops and reaps CAVA and pauses the detector; one static
            // frame stays. On restarts them.
            if let Some(visual) = visual.as_mut() {
                visual.set_display(on);
            }
            next_full = Instant::now();
        }
        let now = Instant::now();
        // The panel follows the audio detector, the quotes loader and its own
        // fade and rotation timers; this reads atomics only.
        let mut panel_dirty = false;
        if let Some(visual) = visual.as_mut() {
            visual.tick(now);
            panel_dirty = visual.take_repaint();
        }
        if now >= next_full {
            let idle =
                idle_via_extension(&surface.c, root).unwrap_or_else(|| started.elapsed().as_secs());
            let track = media.as_ref().and_then(media::Media::line);
            let level = fade.map_or(1.0, |start| {
                fade_level(now.saturating_duration_since(start))
            });
            if level >= 1.0 {
                fade = None;
            }
            faded.palette = dimmed(&cfg.palette, level);
            draw(
                &mut surface,
                &faded,
                &mut text,
                &mut big,
                &mut runic,
                &hostname,
                idle,
                visual.as_mut(),
                track.as_deref(),
                &metrics,
            )?;
            let ms = next_redraw_ms(
                Local::now().timestamp_millis(),
                idle,
                cfg.show_away_after_seconds,
            );
            next_full = now + Duration::from_millis(ms);
            if fade.is_some() {
                next_full = next_full.min(now + FADE_STEP);
            }
        } else if fade.is_none()
            && (visual
                .as_ref()
                .and_then(visual::Visual::next_frame)
                .is_some_and(|due| now >= due)
                || panel_dirty)
        {
            // The panel path makes no X round trip: the idle time is only
            // needed for the away text of a full frame. As in NIRULOCK, the
            // spectrum is painted when CAVA delivers a frame, so each one is
            // shown once. The frame that detects two seconds of silence is
            // drawn flat and is the last.
            draw_cava_frame(&surface, &cfg, &mut visual, &metrics, !hostname.is_empty())?;
        }
        if let Some(media) = media.as_mut() {
            // Starts or stops playerctl only when the spectrum starts or stops.
            media.set_active(visual.as_ref().is_some_and(visual::Visual::cava_live));
            if media.take_changed() {
                next_full = Instant::now();
            }
        }
        surface.c.flush()?;
        // Round trips above may have queued events in x11rb, away from the fd.
        pending = surface.c.poll_for_event()?;
        if pending.is_some() {
            continue;
        }
        let mut deadline = next_full;
        // The next spectrum frame normally wakes the loop through its
        // descriptor; this covers fades and a stalled CAVA.
        for due in [
            visual.as_ref().and_then(visual::Visual::next_frame),
            power.as_ref().and_then(cava::DisplayPower::deadline),
            visual.as_ref().and_then(visual::Visual::deadline),
        ]
        .into_iter()
        .flatten()
        {
            deadline = deadline.min(due);
        }
        // Rounded up: waking just before a deadline would spin.
        let timeout = Duration::from_micros(
            deadline
                .saturating_duration_since(Instant::now())
                .as_nanos()
                .div_ceil(1000)
                .clamp(1, 60_000_000) as u64,
        );
        let [cava_wake, visual_wake] = visual
            .as_ref()
            .map_or([None, None], visual::Visual::wake_fds);
        let ready = wait_readable(
            [
                Some(std::os::fd::AsRawFd::as_raw_fd(surface.c.stream())),
                cava_wake,
                visual_wake,
            ],
            timeout,
        );
        if ready[1] || ready[2] {
            if let Some(visual) = visual.as_mut() {
                visual.woke([ready[1], ready[2]]);
            }
        }
    }
}

/// How long the first frame takes to fade in from black, and how often it is
/// redrawn meanwhile: ten frames, once.
const FADE: Duration = Duration::from_millis(300);
const FADE_STEP: Duration = Duration::from_millis(30);

/// Brightness `elapsed` into the fade, eased so it neither pops nor lingers.
fn fade_level(elapsed: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / FADE.as_secs_f32()).clamp(0.0, 1.0);
    if t >= 1.0 {
        return 1.0;
    }
    t * t * (3.0 - 2.0 * t)
}

/// Every palette colour scaled towards black by `level` (1.0 is unchanged).
fn dimmed(palette: &palette::Palette, level: f32) -> palette::Palette {
    let dim = |colour: u32| {
        let channel = |shift: u32| {
            let value = f32::from(((colour >> shift) & 255) as u8);
            ((value * level.clamp(0.0, 1.0)).round() as u32) << shift
        };
        channel(16) | channel(8) | channel(0)
    };
    palette::Palette {
        background: dim(palette.background),
        foreground: dim(palette.foreground),
        muted: dim(palette.muted),
        border: dim(palette.border),
        focus: dim(palette.focus),
    }
}

/// Longest wait for the dismissing key or button to come up.
const RELEASE_WAIT: Duration = Duration::from_secs(1);

/// Keep the grabs until every key and button is up, at most [`RELEASE_WAIT`].
///
/// The grab swallows the dismissing KeyPress, but its KeyRelease came after
/// the ungrab and reached the window under the pointer, a stray event for a
/// terminal or editor. Everything that arrives meanwhile was meant for the
/// saver and is discarded. Event-driven: one check per release, no polling.
fn wait_for_release(surface: &core::Surface) -> Result<()> {
    let deadline = Instant::now() + RELEASE_WAIT;
    loop {
        while surface.c.poll_for_event()?.is_some() {}
        if !input_held(surface)? {
            return Ok(());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(());
        }
        surface.c.flush()?;
        if surface.c.poll_for_event()?.is_some() {
            continue;
        }
        wait_readable(
            [
                Some(std::os::fd::AsRawFd::as_raw_fd(surface.c.stream())),
                None,
                None,
            ],
            left.max(Duration::from_millis(1)),
        );
    }
}

/// True while any key or pointer button is down.
fn input_held(surface: &core::Surface) -> Result<bool> {
    let keys = surface.c.query_keymap()?.reply()?.keys;
    let pointer = surface.c.query_pointer(surface.win)?.reply()?;
    let buttons = KeyButMask::BUTTON1
        | KeyButMask::BUTTON2
        | KeyButMask::BUTTON3
        | KeyButMask::BUTTON4
        | KeyButMask::BUTTON5;
    Ok(keys.iter().any(|byte| *byte != 0) || u16::from(pointer.mask) & u16::from(buttons) != 0)
}

/// True once the pointer is more than `MOTION_DISMISS_PX` from `origin`.
fn moved_far(origin: (i16, i16), now: (i16, i16)) -> bool {
    let dx = i64::from(now.0) - i64::from(origin.0);
    let dy = i64::from(now.1) - i64::from(origin.1);
    let limit = i64::from(config::MOTION_DISMISS_PX);
    dx * dx + dy * dy > limit * limit
}

fn next_redraw_ms(wall_ms: i64, idle: u64, show_after: u32) -> u64 {
    let clock = (60_000 - wall_ms.rem_euclid(60_000)) as u64;
    let away = if idle < u64::from(show_after) {
        (u64::from(show_after) - idle) * 1000
    } else {
        (60 - idle % 60) * 1000
    };
    clock.min(away).max(1)
}

/// Wait on X, the CAVA silence wake-up and the panel's detector/loader
/// wake-up without periodic polling. Returns which descriptors became
/// readable.
fn wait_readable(fds: [Option<std::os::fd::RawFd>; 3], timeout: Duration) -> [bool; 3] {
    let mut poll = fds.map(|fd| libc::pollfd {
        fd: fd.unwrap_or(-1),
        events: libc::POLLIN,
        revents: 0,
    });
    // To the microsecond: a millisecond timeout would put up to a
    // millisecond of jitter on the 60 fps spectrum clock.
    let timeout = libc::timespec {
        tv_sec: timeout.as_secs().min(86_400) as libc::time_t,
        tv_nsec: timeout.subsec_nanos() as libc::c_long,
    };
    // SAFETY: N valid pollfd values (ppoll ignores a negative unused fd)
    // and a valid timespec; no signal mask.
    let n = unsafe {
        libc::ppoll(
            poll.as_mut_ptr(),
            poll.len() as libc::nfds_t,
            &timeout,
            std::ptr::null(),
        )
    };
    if n <= 0 {
        return [false; 3];
    }
    poll.map(|p| p.fd >= 0 && p.revents & libc::POLLIN != 0)
}

/// The terminal layout's first line: `host:~$ idle`, or `~$ idle` while
/// the hostname is hidden.
fn prompt_line(hostname: &str, word: &str) -> String {
    if hostname.is_empty() {
        format!("~$ {word}")
    } else {
        format!("{hostname}:~$ {word}")
    }
}

/// Show the chosen scene. `shuffle` picks one; `photos` without pictures
/// shows the clock.
fn show(cfg: config::Config, coverage: core::Coverage) -> Result<()> {
    let scene = match cfg.scene {
        config::Scene::Shuffle => scenes::pick(&cfg.shuffle, scenes::random()),
        scene => scene,
    };
    match scene {
        config::Scene::Clock => run(cfg, coverage),
        config::Scene::Photos => {
            let pictures = scenes::photos(&cfg);
            if pictures.is_empty() {
                eprintln!(
                    "niruscreensaver: no PNG or JPEG pictures in {}; showing the clock",
                    cfg.photos_folder
                );
                run(cfg, coverage)
            } else {
                scenes::run(cfg, coverage, scene, pictures)
            }
        }
        scene => scenes::run(cfg, coverage, scene, Vec::new()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = args.first().map(String::as_str).unwrap_or("");
    match arg {
        "--version" => {
            println!("NIRUSCREENSAVER {}", env!("CARGO_PKG_VERSION"));
        }
        "--config" => {
            // Exits 1 when a key has a value that cannot be used: the
            // screensaver would use that key's default.
            let (cfg, report) = config::Config::load_checked();
            println!("{}", cfg.describe());
            if !report.ignored.is_empty() {
                println!("unknown keys (ignored): {}", report.ignored.join(", "));
            }
            let path = config::config_file();
            for problem in &report.problems {
                eprintln!("niruscreensaver: {}: {problem}", path.display());
            }
            if !report.problems.is_empty() {
                std::process::exit(1)
            }
        }
        "--list" | "--settings" | "--set" | "--shuffle" => {
            if let Err(e) = editor::run(&args) {
                eprintln!("niruscreensaver: {e}");
                std::process::exit(2)
            }
        }
        // No argument is the screensaver itself, over every monitor;
        // --preview shows it on the focused (or primary) monitor only, and
        // --preview SCENE shows that scene without changing the setting.
        "--preview" | "" => match config::Config::load() {
            Ok(mut cfg) => {
                // `follow_lock = true`: the lock's look, when it has a scene.
                cfg.follow_the_lock();
                let coverage = if arg == "--preview" {
                    core::Coverage::One
                } else {
                    core::Coverage::All
                };
                // Frugal mode (on battery), only with `battery_saver = true`:
                // the dark scene, kept still (the line moves once a minute),
                // without music; `hifi`, `board`, `noir` and `haxxrain` stay but keep
                // still. By default the chosen scene runs on battery
                // as on the charger. A preview shows what was asked for.
                if arg.is_empty() && cfg.battery_saver && core::frugal_on() {
                    // hifi, board, noir and the haxxrains stay, kept still.
                    if !matches!(
                        cfg.scene,
                        config::Scene::Hifi
                            | config::Scene::Board
                            | config::Scene::Noir
                            | config::Scene::Haxxrain
                            | config::Scene::HaxxrainCalm
                            | config::Scene::AfkClock
                            | config::Scene::Ready
                    ) {
                        cfg.scene = config::Scene::Dark;
                    }
                    cfg.reduced_motion = true;
                }
                if let Some(name) = args.get(1).filter(|_| arg == "--preview") {
                    match config::Scene::parse(name) {
                        Some(scene) => cfg.scene = scene,
                        None => {
                            eprintln!("niruscreensaver: {name:?} is not a scene");
                            std::process::exit(2)
                        }
                    }
                }
                if let Err(e) = show(cfg, coverage) {
                    eprintln!("niruscreensaver: {e}");
                    std::process::exit(1)
                }
            }
            Err(e) => {
                eprintln!("niruscreensaver: {e}");
                std::process::exit(1)
            }
        },
        _ => {
            eprintln!(
                "Usage: niruscreensaver [--version|--config|--preview [SCENE]]\n{}",
                editor::USAGE
            );
            std::process::exit(2)
        }
    }
}

#[cfg(test)]
mod scheduling_tests {
    use super::{moved_far, next_redraw_ms};

    #[test]
    fn the_fade_starts_black_and_ends_at_the_theme() {
        use super::{dimmed, fade_level, Duration, FADE};
        assert_eq!(fade_level(Duration::ZERO), 0.0);
        let half = fade_level(FADE / 2);
        assert!(half > 0.4 && half < 0.6);
        assert_eq!(fade_level(FADE), 1.0);
        assert_eq!(fade_level(FADE * 3), 1.0);
        let theme = crate::palette::Palette::default();
        let black = dimmed(&theme, 0.0);
        assert_eq!(
            [black.foreground, black.muted, black.focus, black.background],
            [0; 4]
        );
        let full = dimmed(&theme, 1.0);
        assert_eq!(full.foreground, theme.foreground);
        assert_eq!(full.focus, theme.focus);
        assert_eq!(dimmed(&theme, 0.5).foreground, 0x737373);
    }

    #[test]
    fn motion_dismisses_only_beyond_24_px() {
        assert!(!moved_far((100, 100), (124, 100)));
        assert!(!moved_far((100, 100), (116, 116)));
        assert!(moved_far((100, 100), (125, 100)));
        assert!(moved_far((100, 100), (80, 80)));
        assert!(moved_far((i16::MAX, i16::MAX), (i16::MIN, i16::MIN)));
    }

    #[test]
    fn waits_for_the_first_visible_change() {
        assert_eq!(next_redraw_ms(0, 0, 60), 60_000);
        assert_eq!(next_redraw_ms(1_500, 58, 60), 2_000);
        assert_eq!(next_redraw_ms(59_750, 60, 60), 250);
        assert_eq!(next_redraw_ms(0, 61, 60), 59_000);
    }
}

#[cfg(test)]
mod layout_tests {
    use super::{snap_spectrum, stack_in, Metrics};

    fn metrics(size: i32, clock: i32) -> Metrics {
        Metrics {
            line: size * 132 / 100,
            ascent: size * 102 / 100,
            descent: size * 30 / 100,
            clock_ascent: clock * 73 / 100,
            clock_descent: 1,
        }
    }

    #[test]
    fn the_cava_column_never_overlaps_and_stays_on_screen() {
        for (w, h) in [
            (800, 600),
            (1280, 800),
            (1920, 1200),
            (2560, 1440),
            (3840, 2160),
        ] {
            for (size, clock) in [(11, 60), (15, 88), (22, 120)] {
                let m = metrics(size, clock);
                for (host, media) in [(false, false), (true, true), (false, true)] {
                    let s = stack_in(w, h, &m, host, media);
                    let (x, y, sw, sh) = s.rect;
                    let (y, sh) = (i32::from(y), i32::from(sh));
                    let mut bands = vec![(s.clock - m.clock_ascent, s.clock + m.clock_descent)];
                    if let Some(b) = s.hostname {
                        bands.push((b - m.ascent, b + m.descent));
                    }
                    bands.push((y, y + sh));
                    if media {
                        bands.push((s.media - m.ascent, s.media + m.descent));
                    }
                    bands.push((s.away - m.ascent, s.away + m.descent));
                    for pair in bands.windows(2) {
                        assert!(pair[0].1 < pair[1].0, "{w}x{h} {size}: {bands:?}");
                    }
                    assert!(
                        bands[0].0 >= 0 && bands.last().unwrap().1 <= h,
                        "{w}x{h}: {bands:?}"
                    );
                    // The panel is centred on the same column as the text.
                    assert!((i32::from(x) * 2 + i32::from(sw) - w).abs() <= 1);
                }
            }
        }
    }

    #[test]
    fn the_block_sits_at_the_optical_centre() {
        let m = metrics(15, 88);
        let s = stack_in(1920, 1200, &m, false, true);
        let middle = (s.clock - m.clock_ascent + s.away + m.descent) / 2;
        assert!((middle - 1200 * 47 / 100).abs() <= 2, "{middle}");
    }

    #[test]
    fn spectrum_widths_fill_exactly_with_bars() {
        for want in [320, 599, 600, 601, 1100] {
            let w = snap_spectrum(want);
            let gap = if w >= 600 { 2 } else { 1 };
            assert_eq!((w - gap * 47) / 48 * 48 + gap * 47, w);
            assert!(w <= want);
        }
    }
}
