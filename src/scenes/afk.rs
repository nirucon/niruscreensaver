//! The `afkclock` scene ("NIRUX afkclock"): NIRULOCK's `afkclock` layout
//! without the prompt. A big segment clock in dim phosphor (or split-flap
//! cards), the time away under it, the chrome NIRUX logo above. The scene
//! is `crate::afkclock`, shared verbatim with NIRULOCK.
//!
//! Silent. Nothing is drawn but what changed: the colon twice a second,
//! the digits and the time away once a minute, a turning card for a few
//! hundred milliseconds. With `reduced_motion` the colon stays lit and the
//! cards do not turn, so the picture changes once a minute. Nothing with
//! the display off.
//!
//! The time away counts from the last real input: NIRUIDLE's
//! `NIRU_LAST_INPUT`, else the X server's idle time when the screensaver
//! started.

use crate::afkclock;
use crate::config::Config;
use crate::core::{Area, Surface};
use crate::Result;
use chrono::Timelike;
use nirukit::retro::{haxxrain, paint};
use std::time::{Duration, Instant};
use x11rb::protocol::xproto::ConnectionExt as _;

const FLIP_FRAME: Duration = Duration::from_nanos((1e9 / afkclock::FLIP_FPS as f64) as u64);

pub struct AfkClock {
    cfg: Config,
    areas: Vec<Area>,
    screens: Vec<((i32, i32), afkclock::Scene)>,
    /// Per monitor: the scene's upload (MIT-SHM where the server has it).
    uploads: Vec<paint::Upload>,
    /// A turning card's next frame, already on the back buffer.
    ready: Vec<paint::Rect>,
    last_t: f32,
    seed: u32,
    /// The last real input, Unix seconds (read once at the start).
    last_input: u64,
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

impl AfkClock {
    pub fn new(cfg: &Config, surface: &Surface) -> Self {
        let mut a = Self {
            cfg: cfg.clone(),
            areas: Vec::new(),
            screens: Vec::new(),
            uploads: Vec::new(),
            ready: Vec::new(),
            last_t: 0.0,
            seed: (super::random() as u32) | 1,
            last_input: haxxrain::last_input_unix(x_idle(surface)),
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
        self.ready.clear();
        // The appearance contract's default `warning` colour (NIRULOCK's).
        let colours = haxxrain::Colours::new(&self.cfg.palette, 0xd7b36a);
        self.screens = self
            .areas
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let scene = afkclock::Scene::new(
                    i32::from(a.width),
                    i32::from(a.height),
                    haxxrain::Role::Saver,
                    colours.clone(),
                    self.cfg.afkclock,
                    self.seed.wrapping_add(i as u32 * 0x9e37),
                    self.cfg.reduced_motion,
                );
                ((i32::from(a.x), i32::from(a.y)), scene)
            })
            .collect();
    }

    /// Bring every scene to `at` and put what changed on the back buffer.
    fn advance(&mut self, s: &Surface, at: Instant, full: bool) -> Result<Vec<paint::Rect>> {
        let began = Instant::now();
        let t = at
            .saturating_duration_since(self.start)
            .as_secs_f32()
            .max(self.last_t);
        self.last_t = t;
        let unix = unix_at(at);
        let local = chrono::Local::now()
            + chrono::Duration::from_std(at.saturating_duration_since(Instant::now()))
                .unwrap_or_default();
        let facts = afkclock::Facts {
            hour: local.hour(),
            minute: local.minute(),
            unix,
            since: self.last_input,
            prompt: None,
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
            wait = wait.min(scene.wait(unix, self.last_input, false));
            drawn.extend(upload.put(s, *x, *y, scene.picture(), &rects)?);
        }
        self.wait = if wait.is_finite() { wait } else { 1.0 };
        if self.trace {
            let area: i64 = drawn.iter().map(|r| i64::from(r.2) * i64::from(r.3)).sum();
            eprintln!(
                "scene {t:.6} afkclock {} {area} {:.3} {:.4}",
                drawn.len(),
                began.elapsed().as_secs_f64() * 1e3,
                unix_at(Instant::now()),
            );
        }
        Ok(drawn)
    }

    fn turning(&self) -> bool {
        self.screens.iter().any(|(_, s)| s.turning())
    }

    /// A turning card's next frame on an even clock; else the next change.
    fn schedule(&mut self, now: Instant) {
        self.next = Some(if self.turning() {
            let due = self.next.unwrap_or(now);
            due.max(now.checked_sub(FLIP_FRAME).unwrap_or(now)) + FLIP_FRAME
        } else {
            now + Duration::from_secs_f64((self.wait + 0.003).clamp(0.002, 60.0))
        });
    }
}

impl super::Show for AfkClock {
    fn redraw(&mut self, s: &mut Surface, now: Instant) -> Result<()> {
        if s.areas != self.areas {
            self.fit(s);
        }
        s.clear(self.cfg.palette.background)?;
        if !self.on {
            self.ready.clear();
            s.present()?;
            return Ok(());
        }
        self.advance(s, now, true)?;
        if self.ready.is_empty() {
            self.schedule(now);
        }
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
        let mut ready = std::mem::take(&mut self.ready);
        if ready.is_empty() {
            let at = if now.saturating_duration_since(due) < FLIP_FRAME {
                due
            } else {
                now
            };
            ready = self.advance(s, at, false)?;
        }
        for (x, y, w, h) in ready {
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
        // A turning card's next frame is drawn ahead through MIT-SHM, so it
        // reaches the screen on time on a slow CPU.
        let shared = self.uploads.iter().all(paint::Upload::shared);
        if self.turning() && shared {
            if let Some(next) = self.next {
                self.ready = self.advance(s, next, false)?;
            }
        }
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
        self.ready.clear();
        self.next = on.then(Instant::now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_turn_at_thirty_frames_a_second() {
        assert!(FLIP_FRAME >= Duration::from_millis(30) && FLIP_FRAME <= Duration::from_millis(40));
    }

    #[test]
    fn the_wall_clock_follows_the_instant() {
        let now = Instant::now();
        let a = unix_at(now);
        let b = unix_at(now + Duration::from_secs(2));
        assert!((b - a - 2.0).abs() < 0.05, "{a} {b}");
    }
}
