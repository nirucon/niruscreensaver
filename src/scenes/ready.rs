//! The `ready` scene ("NIRUX ready"): NIRULOCK's `ready` layout without
//! the prompt. An 8-bit start screen (a border, the NIRUX logo in block
//! graphics, BASIC's banner and READY.) that types a small program once a
//! minute: `LIST`, then `RUN`, which prints the time, the time away and
//! the day's quote, then READY. and the cursor blinks. The scene is
//! NIRUKIT's (`nirukit::retro::ready`), shared with NIRULOCK, so the lock
//! that follows looks the same to the pixel above its prompt.
//!
//! Silent. Nothing is drawn but what changed: a typed character, a printed
//! line, the cursor twice a second. With `reduced_motion` the program
//! appears at once and the cursor stays lit, so the picture changes once a
//! minute. Nothing with the display off.
//!
//! The day's quote comes from the collections the lock and the clock scene
//! use (`quotes`), the same one all day.

use crate::config::Config;
use crate::core::{Area, Surface};
use crate::Result;
use chrono::Timelike;
use nirukit::retro::{haxxrain, paint, quotes, ready};
use std::time::{Duration, Instant};
use x11rb::protocol::xproto::ConnectionExt as _;

pub struct Ready {
    cfg: Config,
    areas: Vec<Area>,
    screens: Vec<((i32, i32), ready::Scene)>,
    /// Per monitor: the scene's upload (MIT-SHM where the server has it).
    uploads: Vec<paint::Upload>,
    /// The last real input, Unix seconds (read once at the start).
    last_input: u64,
    /// The day's quote, its lines and attribution.
    quote: Vec<String>,
    on: bool,
    start: Instant,
    next: Option<Instant>,
    /// Seconds from the last frame to the next change.
    wait: f64,
    trace: bool,
}

/// The X server's idle seconds (MIT-SCREEN-SAVER), if it can tell.
fn x_idle(s: &Surface) -> Option<u64> {
    use x11rb::{connection::Connection as _, protocol::screensaver::ConnectionExt as _};
    let root = s.c.setup().roots[s.screen_num].root;
    let info = s.c.screensaver_query_info(root).ok()?.reply().ok()?;
    Some(u64::from(info.ms_since_user_input) / 1000)
}

/// The wall clock at `at`, Unix seconds with the fraction.
fn unix_at(at: Instant) -> f64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let ahead = at.saturating_duration_since(Instant::now()).as_secs_f64();
    let behind = Instant::now().saturating_duration_since(at).as_secs_f64();
    now + ahead - behind
}

/// The quote for a day (days since 1970): the same all day, another the
/// next.
pub fn day_quote(pool: &[quotes::Quote], day: i64) -> Vec<String> {
    if pool.is_empty() {
        return Vec::new();
    }
    let i = paint::hash(day as u32 ^ 0x6861_7661) as usize % pool.len();
    let q = &pool[i];
    q.lines.iter().chain(&q.attribution).cloned().collect()
}

impl Ready {
    pub fn new(cfg: &Config, surface: &Surface) -> Self {
        // The collections, read once (small files; the built-in ones when
        // there are none).
        let pool = match quotes::base() {
            Some(base) => quotes::load(&quotes::snapshot(&base, &cfg.quotes), &cfg.quotes),
            None => quotes::builtin(&cfg.quotes),
        };
        let day = {
            use chrono::Datelike;
            chrono::Local::now().date_naive().num_days_from_ce()
        };
        let mut a = Self {
            cfg: cfg.clone(),
            areas: Vec::new(),
            screens: Vec::new(),
            uploads: Vec::new(),
            last_input: haxxrain::last_input_unix(x_idle(surface)),
            quote: day_quote(&pool, i64::from(day)),
            on: true,
            start: Instant::now(),
            next: Some(Instant::now()),
            wait: 0.5,
            trace: std::env::var_os("NIRU_SCENE_TRACE").is_some_and(|v| v == "1"),
        };
        a.fit(surface);
        a
    }

    fn fit(&mut self, s: &Surface) {
        self.areas = s.areas.clone();
        let version = ready::nirux_version();
        self.screens = self
            .areas
            .iter()
            .map(|a| {
                let scene = ready::Scene::new(
                    i32::from(a.width),
                    i32::from(a.height),
                    haxxrain::Role::Saver,
                    &self.cfg.palette,
                    &self.cfg.ready,
                    version.as_deref(),
                    self.cfg.reduced_motion,
                );
                ((i32::from(a.x), i32::from(a.y)), scene)
            })
            .collect();
    }

    /// Bring every scene to `at` and put what changed on the back buffer.
    fn advance(&mut self, s: &Surface, at: Instant, full: bool) -> Result<Vec<paint::Rect>> {
        let began = Instant::now();
        let t = at.saturating_duration_since(self.start).as_secs_f32();
        let unix = unix_at(at);
        let local = chrono::Local::now()
            + chrono::Duration::from_std(at.saturating_duration_since(Instant::now()))
                .unwrap_or_default();
        let facts = ready::Facts {
            unix,
            local: local.num_seconds_from_midnight(),
            since: self.last_input,
            user: "",
            prompt: None,
            quote: (!self.quote.is_empty()).then_some(self.quote.as_slice()),
        };
        let mut drawn = Vec::new();
        self.uploads
            .resize_with(self.screens.len(), paint::Upload::new);
        for upload in &mut self.uploads {
            upload.begin(&s.c)?;
        }
        let mut wait = f64::INFINITY;
        for (((x, y), scene), upload) in self.screens.iter_mut().zip(&mut self.uploads) {
            if full {
                scene.redraw_all();
            }
            let rects = scene.update(t, &facts);
            wait = wait.min(scene.wait(unix));
            drawn.extend(upload.put(s, *x, *y, scene.picture(), &rects)?);
        }
        self.wait = if wait.is_finite() { wait } else { 1.0 };
        if self.trace {
            let area: i64 = drawn.iter().map(|r| i64::from(r.2) * i64::from(r.3)).sum();
            eprintln!(
                "scene {t:.6} ready {} {area} {:.3} {:.4}",
                drawn.len(),
                began.elapsed().as_secs_f64() * 1e3,
                unix_at(Instant::now()),
            );
        }
        Ok(drawn)
    }

    fn schedule(&mut self, now: Instant) {
        self.next = Some(now + Duration::from_secs_f64((self.wait + 0.003).clamp(0.002, 60.0)));
    }
}

impl super::Show for Ready {
    fn redraw(&mut self, s: &mut Surface, now: Instant) -> Result<()> {
        if s.areas != self.areas {
            self.fit(s);
        }
        let ground = self
            .screens
            .first()
            .map_or(self.cfg.palette.background, |(_, sc)| sc.ground());
        s.clear(ground)?;
        if !self.on {
            s.present()?;
            return Ok(());
        }
        self.advance(s, now, true)?;
        self.schedule(now);
        s.present()?;
        Ok(())
    }

    fn step(&mut self, s: &mut Surface, now: Instant) -> Result<()> {
        if !self.on {
            return Ok(());
        }
        let Some(due) = self.next else {
            return Ok(());
        };
        let at = if now.saturating_duration_since(due) < Duration::from_millis(50) {
            due
        } else {
            now
        };
        for (x, y, w, h) in self.advance(s, at, false)? {
            let (x, y) = (paint::clamp16(x), paint::clamp16(y));
            s.c.copy_area(
                s.back,
                s.win,
                s.gc,
                x,
                y,
                x,
                y,
                w.clamp(0, 65535) as u16,
                h.clamp(0, 65535) as u16,
            )?;
        }
        x11rb::connection::Connection::flush(&s.c)?;
        self.schedule(now);
        Ok(())
    }

    fn deadline(&self) -> Option<Instant> {
        if !self.on {
            return None;
        }
        self.next
    }

    fn display(&mut self, on: bool) {
        self.on = on;
        self.next = on.then(Instant::now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_keeps_its_quote() {
        let pool = quotes::builtin(&["havamal-en".to_string()]);
        assert!(!pool.is_empty());
        assert_eq!(day_quote(&pool, 20_000), day_quote(&pool, 20_000));
        let days: std::collections::HashSet<Vec<String>> =
            (0..10).map(|d| day_quote(&pool, 20_000 + d)).collect();
        assert!(days.len() > 3);
        assert!(day_quote(&[], 1).is_empty());
    }

    #[test]
    fn the_wall_clock_follows_the_instant() {
        let now = Instant::now();
        let a = unix_at(now);
        let b = unix_at(now + Duration::from_secs(2));
        assert!((b - a - 2.0).abs() < 0.05, "{a} {b}");
    }
}
