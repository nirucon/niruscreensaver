//! The `hifi`, `board` and `noir` scenes: NIRULOCK's layouts of the same
//! names without the prompt, drawn by NIRUKIT (`nirukit::retro::{hifi,
//! board, noir}`).
//!
//! - `hifi`: a 1970s hi-fi rack whose VU needles follow NIRUAUVI's left
//!   and right levels and whose cassette turns while music plays; still
//!   in silence, needles at rest without NIRUAUVI.
//! - `board`: a split-flap board: the date and clock, AWAY SINCE (when the
//!   saver came), NOW PLAYING, NEXT (from NIRUBAR's calendars) and a
//!   quote. Private by default: NIRULOCK's `[board] show_details` in
//!   `lock.toml` also decides here whether titles show.
//! - `noir`: a 1940s film noir room with rain on the window and a typed
//!   quote, and the clock under it.
//!
//! All three are silent here (the flap rattle and the rain are NIRULOCK's),
//! draw nothing with the display off, keep still with `reduced_motion` or
//! on the battery saver, and wake only when something moves or changes.

use super::Show;
use crate::config::{Config, Scene as Kind};
use crate::core::{Area, Surface, TextRenderer};
use crate::{audio, Result};
use chrono::{Datelike, Local, Timelike};
use nirukit::retro::{agenda, board, hifi, levels::Levels, media::Media, noir, paint, quotes};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use x11rb::protocol::xproto::ConnectionExt as _;

const FRAME_60: Duration = Duration::from_nanos(1_000_000_000 / 60);
const BOARD_QUOTE: Duration = Duration::from_secs(180);
const AGENDA_EVERY: Duration = Duration::from_secs(15 * 60);

enum Picture {
    Hifi(Box<hifi::Scene>),
    Board(board::Scene),
    Noir(Box<noir::Scene>),
}

impl Picture {
    fn img(&self) -> Option<&paint::Img> {
        match self {
            Self::Hifi(s) => s.picture(),
            Self::Board(s) => s.picture(),
            Self::Noir(s) => Some(s.picture()),
        }
    }
}

/// One monitor: the scene's top left, the scene, and the clock's baseline
/// under it (none for the board, which has its own).
struct Place {
    x: i32,
    y: i32,
    pic: Picture,
    clock: Option<(i16, i16)>,
}

/// NIRULOCK's `[board] show_details` from `lock.toml`.
fn board_details() -> bool {
    let path = crate::config::config_file().with_file_name("lock.toml");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| text.parse::<toml::Value>().ok())
        .and_then(|v| v.get("board")?.get("show_details")?.as_bool())
        .unwrap_or(false)
}

pub struct Vintage {
    cfg: Config,
    kind: Kind,
    clock_font: TextRenderer,
    font: TextRenderer,
    areas: Vec<Area>,
    places: Vec<Place>,
    /// Per place: its picture's upload (MIT-SHM where the server has it;
    /// PutImage as before otherwise).
    uploads: Vec<paint::Upload>,
    on: bool,
    start: Instant,
    last: Option<Instant>,
    next: Option<Instant>,
    minute: String,
    wake: Option<(UnixStream, UnixStream)>,
    /// When a helper last woke the loop, until the next step.
    woken: Option<Instant>,
    audio: Option<audio::Audio>,
    levels: Option<Levels>,
    rack: Option<hifi::Rack>,
    flaps: board::Board,
    rows: Vec<String>,
    loader: Option<quotes::Loader>,
    quotes: Vec<quotes::Quote>,
    deck: quotes::Deck,
    quote: Option<quotes::Quote>,
    quote_due: Option<Instant>,
    agenda: Option<mpsc::Receiver<Option<agenda::Upcoming>>>,
    upcoming: Option<agenda::Upcoming>,
    agenda_due: Option<Instant>,
    media: Option<Media>,
    details: bool,
    away_since: String,
    trace: bool,
}

impl Vintage {
    pub fn new(cfg: &Config, text: &TextRenderer, surface: &Surface, kind: Kind) -> Self {
        let wake = UnixStream::pair().ok().and_then(|(r, w)| {
            r.set_nonblocking(true).ok()?;
            w.set_nonblocking(true).ok()?;
            Some((r, w))
        });
        let writer = || wake.as_ref().and_then(|(_, w)| w.try_clone().ok());
        let details = kind == Kind::Board && board_details();
        let now = Instant::now();
        let mut v = Self {
            cfg: cfg.clone(),
            kind,
            clock_font: text.at_size((cfg.font_size * 2.2).max(cfg.font_size + 8.0)),
            font: text.at_size(cfg.font_size),
            areas: Vec::new(),
            places: Vec::new(),
            uploads: Vec::new(),
            on: true,
            start: now,
            last: None,
            next: Some(now),
            minute: String::new(),
            audio: matches!(kind, Kind::Hifi | Kind::Board)
                .then(|| audio::Audio::start("niruscreensaver", writer())),
            levels: (kind == Kind::Hifi).then(Levels::new),
            // A still rack looks the same every time (for golden images).
            rack: (kind == Kind::Hifi).then(|| {
                hifi::Rack::new(if cfg.reduced_motion {
                    0
                } else {
                    super::random() as u32
                })
            }),
            flaps: board::Board::new(),
            rows: Vec::new(),
            loader: matches!(kind, Kind::Board | Kind::Noir)
                .then(|| quotes::Loader::start(writer(), cfg.quotes.clone()))
                .flatten(),
            quotes: Vec::new(),
            deck: quotes::Deck::new(super::random()),
            quote: None,
            quote_due: None,
            agenda: None,
            upcoming: None,
            agenda_due: (kind == Kind::Board).then_some(now),
            media: (details).then(|| writer().map(Media::with_wake)).flatten(),
            details,
            away_since: Local::now().format("%H:%M").to_string(),
            trace: std::env::var_os("NIRU_SCENE_TRACE").is_some_and(|v| v == "1"),
            wake,
            woken: None,
        };
        v.fit(surface);
        v
    }

    /// A scene for every monitor, sized to it.
    fn fit(&mut self, s: &Surface) {
        self.areas = s.areas.clone();
        let (uw, uh, max) = match self.kind {
            Kind::Hifi => (hifi::UW, hifi::UH, hifi::MAX_SCALE),
            Kind::Board => (board::UW, board::UH, board::MAX_SCALE),
            _ => (noir::UW, noir::UH, noir::MAX_SCALE),
        };
        // Room for the clock under the hi-fi and the film.
        let clock_h = i32::from(self.clock_font.line_height());
        let block = if self.kind == Kind::Board {
            0
        } else {
            clock_h * 2
        };
        let pal = &self.cfg.palette;
        // The appearance contract's default `warning` colour (NIRULOCK's).
        let warning = 0xd7b36a;
        let t = self.start.elapsed().as_secs_f32();
        self.places = self
            .areas
            .iter()
            .filter_map(|a| {
                let rect = (
                    i32::from(a.x),
                    i32::from(a.y),
                    i32::from(a.width),
                    i32::from(a.height),
                );
                let (place, top, bottom) = paint::arrange(rect, uw, uh, block, max);
                let (x, y, scale) = place?;
                let pic = match self.kind {
                    Kind::Hifi => Picture::Hifi(Box::new(hifi::Scene::new(
                        scale,
                        hifi::Colours::new(pal, warning),
                        &self.font,
                    ))),
                    Kind::Board => Picture::Board(board::Scene::new(
                        scale,
                        board::Colours::new(pal, warning),
                        &self.font,
                    )),
                    _ => {
                        let mut n =
                            noir::Scene::new(scale, noir::Colours::new(pal, warning), &self.font);
                        if let Some(q) = &self.quote {
                            n.set_quote(
                                &q.lines,
                                q.attribution.first().map(String::as_str),
                                t,
                                true,
                            );
                        }
                        Picture::Noir(Box::new(n))
                    }
                };
                let clock = (block > 0).then(|| {
                    let centre = (rect.0 + rect.2 / 2) as i16;
                    let base = top
                        + (bottom - top).min(block) / 2
                        + i32::from(self.clock_font.ascent()) / 2;
                    (centre, paint::clamp16(base))
                });
                Some(Place { x, y, pic, clock })
            })
            .collect();
    }

    fn collect(&mut self, now: Instant) {
        if let Some(q) = self.loader.as_ref().and_then(quotes::Loader::take) {
            self.quotes = q;
            self.quote_due = (self.kind == Kind::Board).then_some(now);
        }
        if let Some(rx) = self.agenda.as_ref() {
            match rx.try_recv() {
                Ok(next) => {
                    self.upcoming = next;
                    self.agenda = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.agenda = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.kind == Kind::Board
            && self.agenda.is_none()
            && self.agenda_due.is_some_and(|d| now >= d)
        {
            let (send, receive) = mpsc::channel();
            let wake = self.wake.as_ref().and_then(|(_, w)| w.try_clone().ok());
            let at = Local::now().timestamp();
            if std::thread::Builder::new()
                .name("niruscreensaver-agenda".into())
                .spawn(move || {
                    let _ = send.send(agenda::next(at));
                    if let Some(mut w) = wake {
                        let _ = std::io::Write::write(&mut w, &[1]);
                    }
                })
                .is_ok()
            {
                self.agenda = Some(receive);
            }
            self.agenda_due = Some(now + AGENDA_EVERY);
        }
        if self
            .upcoming
            .as_ref()
            .is_some_and(|u| u.at < Local::now().timestamp())
        {
            self.upcoming = None;
            self.agenda_due = Some(now);
        }
    }

    fn pick_quote(&mut self) -> Option<quotes::Quote> {
        for _ in 0..self.quotes.len().min(40) {
            let q = &self.quotes[self.deck.draw(self.quotes.len())?];
            let fits = match self.kind {
                Kind::Board => board::wrap_quote(q).is_some(),
                _ => q.lines.iter().map(|l| l.chars().count() + 1).sum::<usize>() <= 170,
            };
            if fits {
                return Some(q.clone());
            }
        }
        None
    }

    fn board_facts(&self) -> board::Facts {
        let now = Local::now();
        let swedish = board::swedish();
        let heard = self
            .audio
            .as_ref()
            .is_some_and(|a| a.heard() == audio::Heard::Playing);
        let playing = if heard {
            match self.media.as_ref().and_then(Media::line) {
                Some(line) => board::Playing::Track(line),
                None => board::Playing::Music,
            }
        } else {
            board::Playing::Nothing
        };
        let next = self.upcoming.as_ref().map(|u| board::Next {
            when: if u.start.date() == now.date_naive() {
                u.start.format("%H:%M").to_string()
            } else {
                format!(
                    "{} {}",
                    board::weekday_text(u.start.weekday().num_days_from_monday(), swedish),
                    u.start.format("%H:%M")
                )
            },
            title: u.title.clone(),
        });
        board::Facts {
            date: board::date_text(
                now.weekday().num_days_from_monday(),
                now.day(),
                now.month(),
                swedish,
            ),
            clock: format!("{:02}:{:02}", now.hour(), now.minute()),
            away_since: self.away_since.clone(),
            playing,
            next,
            quote: self.quote.clone(),
            details: self.details,
            swedish,
        }
    }

    /// Move the scenes on to `now`; returns per monitor the rectangles that
    /// changed, and whether anything still moves.
    fn advance(&mut self, now: Instant) -> (Vec<Vec<paint::Rect>>, bool) {
        self.collect(now);
        let t = now.saturating_duration_since(self.start).as_secs_f32();
        let dt = self
            .last
            .map_or(0.0, |l| now.saturating_duration_since(l).as_secs_f32());
        self.last = Some(now);
        let reduced = self.cfg.reduced_motion;
        let mut changes = Vec::new();
        let busy;
        match self.kind {
            Kind::Hifi => {
                let heard = self
                    .audio
                    .as_ref()
                    .map_or(audio::Heard::Silent, audio::Audio::heard);
                let levels = self.levels.as_mut().expect("hifi has levels");
                levels.want(self.on && !reduced && heard != audio::Heard::Silent);
                let sample = levels.sample(now);
                let listening = levels.connected() && !levels.silent();
                let facts = hifi::Facts {
                    sample,
                    playing: heard == audio::Heard::Playing,
                    wrong: false,
                    reduced,
                };
                let rack = self.rack.as_mut().expect("hifi has a rack");
                let (look, moving) = rack.step(&facts, "", dt);
                busy = moving || listening || !sample.caught_up;
                levels.set_quiet(!busy);
                if self.trace {
                    eprintln!(
                        "scene {t:.6} hifi 0 {} {} {}",
                        look.needles[0], look.needles[1], look.lamps[0]
                    );
                }
                for p in &mut self.places {
                    if let Picture::Hifi(s) = &mut p.pic {
                        changes.push(s.update(&look));
                    }
                }
            }
            Kind::Board => {
                if self.quote.is_none() || self.quote_due.is_some_and(|d| now >= d) {
                    if let Some(q) = self.pick_quote() {
                        self.quote = Some(q);
                    }
                    self.quote_due = (!self.quotes.is_empty()).then(|| now + BOARD_QUOTE);
                }
                let heard = self
                    .audio
                    .as_ref()
                    .is_some_and(|a| a.heard() == audio::Heard::Playing);
                if let Some(m) = self.media.as_mut() {
                    m.set_active(heard && self.on);
                }
                let rows = board::lines(&self.board_facts());
                if rows != self.rows {
                    let first = self.rows.is_empty();
                    self.flaps.set(&rows, t, first || reduced);
                    self.rows = rows;
                }
                let (flaps, moving) = self.flaps.look(t);
                busy = moving;
                if self.trace {
                    eprintln!(
                        "scene {t:.6} board {}",
                        flaps.iter().filter(|f| f.from != f.to).count()
                    );
                }
                for p in &mut self.places {
                    if let Picture::Board(s) = &mut p.pic {
                        changes.push(s.update(&flaps, false));
                    }
                }
            }
            _ => {
                let need = self
                    .places
                    .iter()
                    .any(|p| matches!(&p.pic, Picture::Noir(n) if n.wants_quote(t)));
                if need {
                    if let Some(q) = self.pick_quote().or_else(|| self.quote.clone()) {
                        for p in &mut self.places {
                            if let Picture::Noir(n) = &mut p.pic {
                                n.set_quote(
                                    &q.lines,
                                    q.attribution.first().map(String::as_str),
                                    t,
                                    reduced,
                                );
                            }
                        }
                        self.quote = Some(q);
                    }
                }
                busy = !reduced;
                if self.trace {
                    eprintln!("scene {t:.6} noir");
                }
                let facts = noir::Facts {
                    wrong: false,
                    reduced,
                };
                for p in &mut self.places {
                    if let Picture::Noir(n) = &mut p.pic {
                        changes.push(n.update(t, &facts));
                    }
                }
            }
        }
        (changes, busy)
    }

    fn frame(&self) -> Duration {
        match self.kind {
            Kind::Noir => Duration::from_secs_f32(1.0 / noir::FPS),
            _ => FRAME_60,
        }
    }

    fn schedule(&mut self, now: Instant, busy: bool) {
        let frame = self.frame();
        self.next = busy.then(|| {
            let due = self
                .next
                .unwrap_or(now)
                .max(now.checked_sub(frame).unwrap_or(now));
            due + frame
        });
        if !busy {
            self.last = None;
        }
    }

    fn draw_clocks(&mut self, s: &Surface) -> Result<()> {
        let clock = Local::now().format("%H:%M").to_string();
        self.minute = Local::now().format("%Y%m%d%H%M").to_string();
        let pal = &self.cfg.palette;
        for p in &self.places {
            if let Some((cx, base)) = p.clock {
                // Clear the line first: the clock is drawn over the last one.
                let h = i32::from(self.clock_font.line_height());
                let top = i32::from(base) - i32::from(self.clock_font.ascent()) - 2;
                let w = i32::from(self.clock_font.width("00:00")) + 16;
                s.c.change_gc(
                    s.gc,
                    &x11rb::protocol::xproto::ChangeGCAux::new().foreground(pal.background),
                )?;
                s.c.poly_fill_rectangle(
                    s.back,
                    s.gc,
                    &[x11rb::protocol::xproto::Rectangle {
                        x: paint::clamp16(i32::from(cx) - w / 2),
                        y: paint::clamp16(top),
                        width: w as u16,
                        height: (h + 4) as u16,
                    }],
                )?;
            }
        }
        for i in 0..self.places.len() {
            if let Some((cx, base)) = self.places[i].clock {
                self.clock_font.draw_centred(
                    &s.c,
                    s.gc,
                    s.back,
                    s.depth,
                    cx,
                    base,
                    &clock,
                    pal.foreground,
                    pal.background,
                )?;
            }
        }
        Ok(())
    }

    /// One upload per place; each asks, without waiting, that the server
    /// confirm the reads of the last frame (see `paint::Upload::begin`).
    fn begin_uploads(&mut self, s: &Surface) -> Result<()> {
        self.uploads
            .resize_with(self.places.len(), paint::Upload::new);
        for upload in &mut self.uploads {
            upload.begin(&s.c)?;
        }
        Ok(())
    }

    fn minute_changed(&self) -> bool {
        Local::now().format("%Y%m%d%H%M").to_string() != self.minute
    }

    fn next_minute(&self, now: Instant) -> Instant {
        let n = Local::now();
        let left = 60_000
            - (u64::from(n.second()) * 1000 + u64::from(n.timestamp_subsec_millis())).min(59_999);
        now + Duration::from_millis(left + 5)
    }
}

impl Show for Vintage {
    fn redraw(&mut self, s: &mut Surface, now: Instant) -> Result<()> {
        if s.areas != self.areas {
            self.fit(s);
        }
        s.clear(self.cfg.palette.background)?;
        if !self.on {
            s.present()?;
            return Ok(());
        }
        let (_, busy) = self.advance(now);
        self.begin_uploads(s)?;
        for (p, upload) in self.places.iter().zip(&mut self.uploads) {
            if let Some(img) = p.pic.img() {
                upload.put(&*s, p.x, p.y, img, &[(0, 0, img.w, img.h)])?;
            }
        }
        self.draw_clocks(s)?;
        s.present()?;
        self.schedule(now, busy);
        Ok(())
    }

    fn step(&mut self, s: &mut Surface, now: Instant) -> Result<()> {
        if !self.on {
            return Ok(());
        }
        if self.minute_changed() {
            self.draw_clocks(s)?;
            for p in &self.places {
                if let Some((cx, base)) = p.clock {
                    let h = i32::from(self.clock_font.line_height()) + 8;
                    let w = i32::from(self.clock_font.width("00:00")) + 16;
                    s.present_rect(
                        paint::clamp16(i32::from(cx) - w / 2),
                        paint::clamp16(i32::from(base) - h),
                        w as u16,
                        (h + 8) as u16,
                    )?;
                }
            }
        }
        self.woken = None;
        let (changes, busy) = self.advance(now);
        self.begin_uploads(s)?;
        for ((p, rects), upload) in self.places.iter().zip(changes).zip(&mut self.uploads) {
            let Some(img) = p.pic.img() else {
                continue;
            };
            for (x, y, w, h) in upload.put(&*s, p.x, p.y, img, &rects)? {
                s.present_rect(
                    paint::clamp16(x),
                    paint::clamp16(y),
                    w.clamp(0, 65535) as u16,
                    h.clamp(0, 65535) as u16,
                )?;
            }
        }
        self.schedule(now, busy);
        Ok(())
    }

    fn deadline(&self) -> Option<Instant> {
        if !self.on {
            return None;
        }
        let now = Instant::now();
        let board = self.kind == Kind::Board;
        [
            self.next,
            self.woken,
            Some(self.next_minute(now)),
            self.quote_due.filter(|_| board),
            self.agenda_due.filter(|_| board && self.agenda.is_none()),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn display(&mut self, on: bool) {
        self.on = on;
        if let Some(a) = self.audio.as_ref() {
            a.set_enabled(on);
        }
        if !on {
            if let Some(l) = self.levels.as_mut() {
                l.want(false);
            }
            if let Some(m) = self.media.as_mut() {
                m.set_active(false);
            }
            self.next = None;
            self.last = None;
        }
    }

    fn wake_fds(&self) -> [Option<RawFd>; 2] {
        [
            self.wake.as_ref().map(|(r, _)| r.as_raw_fd()),
            self.levels.as_ref().and_then(Levels::wake_fd),
        ]
    }

    fn woke(&mut self, ready: [bool; 2]) {
        if ready[0] {
            if let Some((r, _)) = self.wake.as_mut() {
                let mut buf = [0u8; 64];
                while matches!(std::io::Read::read(r, &mut buf), Ok(n) if n > 0) {}
            }
        }
        if ready[1] {
            if let Some(l) = self.levels.as_mut() {
                l.woke();
            }
        }
        self.woken = Some(Instant::now());
    }
}
