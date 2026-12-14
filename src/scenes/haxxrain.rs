//! The `haxxrain` scene ("NIRUX haxxrain"): NIRULOCK's `haxxrain` layout
//! without the prompt. Binary rain behind the chrome NIRUX logo, a decoded
//! band of text gliding by now and then; the logo dissolves into the rain
//! and forms again elsewhere every few minutes (burn-in protection). The
//! scene is NIRUKIT's (`nirukit::retro::haxxrain`).
//!
//! Silent. 15 frames a second while the display is on, only the cells that
//! changed; nothing with the display off. With `reduced_motion` the rain
//! stands still and the logo moves once a minute without the dissolve.
//!
//! The rain and the decoded band spell "NIRUX", "A MINIMAL X11 DESKTOP",
//! the clock (HH:MM) and the time away ("AFK 17 MIN"), counted from the
//! last real input: NIRUIDLE's `NIRU_LAST_INPUT`, else the X server's idle
//! time when the screensaver started. So it reads at least the idle
//! timeout. The host name is never shown here: `show_hostname` is accepted
//! and ignored by this scene.

use crate::config::Config;
use crate::core::{Area, Surface, TextRenderer};
use crate::Result;
use chrono::Local;
use nirukit::retro::{haxxrain, paint};
use std::time::{Duration, Instant};
use x11rb::protocol::xproto::ConnectionExt as _;

const FRAME: Duration = Duration::from_nanos((1e9 / haxxrain::FPS as f64) as u64);

pub struct Haxxrain {
    cfg: Config,
    font: TextRenderer,
    areas: Vec<Area>,
    screens: Vec<((i32, i32), haxxrain::Scene)>,
    seed: u32,
    /// The last real input, Unix seconds (read once at the start).
    last_input: u64,
    on: bool,
    start: Instant,
    next: Option<Instant>,
    trace: bool,
    /// The scenes' own share of a frame, for the trace.
    update_ms: f64,
}

/// The X server's idle seconds (MIT-SCREEN-SAVER), if it can tell.
fn x_idle(s: &Surface) -> Option<u64> {
    use x11rb::{connection::Connection as _, protocol::screensaver::ConnectionExt as _};
    let root = s.c.setup().roots[s.screen_num].root;
    let info = s.c.screensaver_query_info(root).ok()?.reply().ok()?;
    Some(u64::from(info.ms_since_user_input) / 1000)
}

impl Haxxrain {
    pub fn new(cfg: &Config, text: &TextRenderer, surface: &Surface) -> Self {
        let mut h = Self {
            cfg: cfg.clone(),
            font: text.at_size(cfg.font_size),
            areas: Vec::new(),
            screens: Vec::new(),
            seed: (super::random() as u32) | 1,
            last_input: haxxrain::last_input_unix(x_idle(surface)),
            on: true,
            start: Instant::now(),
            next: Some(Instant::now()),
            trace: std::env::var_os("NIRU_SCENE_TRACE").is_some_and(|v| v == "1"),
            update_ms: 0.0,
        };
        h.fit(surface);
        h
    }

    /// A scene for every monitor, sized to it.
    fn fit(&mut self, s: &Surface) {
        self.areas = s.areas.clone();
        // The appearance contract's default `warning` colour (NIRULOCK's).
        let colours = haxxrain::Colours::new(&self.cfg.palette, 0xd7b36a);
        let reduced = self.cfg.reduced_motion;
        self.screens = self
            .areas
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let scene = haxxrain::Scene::new(
                    i32::from(a.width),
                    i32::from(a.height),
                    haxxrain::Role::Saver,
                    colours.clone(),
                    Some(&self.font),
                    self.seed.wrapping_add(i as u32 * 0x9e37),
                    reduced,
                );
                ((i32::from(a.x), i32::from(a.y)), scene)
            })
            .collect();
    }

    /// Bring every scene to now and put what changed on the back buffer.
    /// Returns the window rectangles drawn.
    fn advance(&mut self, s: &Surface, now: Instant, full: bool) -> Result<Vec<paint::Rect>> {
        let t = now.saturating_duration_since(self.start).as_secs_f32();
        let time = Local::now().format("%H:%M").to_string();
        let afk = haxxrain::afk_text(haxxrain::now_unix().saturating_sub(self.last_input));
        let facts = haxxrain::Facts {
            time: &time,
            afk: &afk,
            prompt: None,
        };
        let mut drawn = Vec::new();
        for ((x, y), scene) in &mut self.screens {
            if full {
                scene.redraw_all();
            }
            let u = Instant::now();
            let rects = scene.update(t, &facts);
            self.update_ms += u.elapsed().as_secs_f64() * 1e3;
            drawn.extend(paint::put(s, *x, *y, scene.picture(), &rects)?);
        }
        if self.trace {
            let area: i64 = drawn.iter().map(|r| i64::from(r.2) * i64::from(r.3)).sum();
            eprintln!(
                "scene {t:.6} haxxrain {} {area} {:.3} {:.3}",
                drawn.len(),
                now.elapsed().as_secs_f64() * 1e3,
                std::mem::take(&mut self.update_ms)
            );
        }
        self.schedule(now);
        Ok(drawn)
    }

    /// The next frame on an even clock; with reduced motion the next
    /// minute (the logo's move).
    fn schedule(&mut self, now: Instant) {
        self.next = Some(if self.cfg.reduced_motion {
            let t = now.saturating_duration_since(self.start).as_secs_f32();
            let left = 60.0 - t % 60.0;
            now + Duration::from_secs_f32(left.max(0.05))
        } else {
            let due = self.next.unwrap_or(now);
            due.max(now.checked_sub(FRAME).unwrap_or(now)) + FRAME
        });
    }
}

impl super::Show for Haxxrain {
    fn redraw(&mut self, s: &mut Surface, now: Instant) -> Result<()> {
        if s.areas != self.areas {
            self.fit(s);
        }
        s.clear(self.cfg.palette.background)?;
        if !self.on {
            s.present()?;
            return Ok(());
        }
        self.advance(s, now, true)?;
        s.present()?;
        Ok(())
    }

    fn step(&mut self, s: &mut Surface, now: Instant) -> Result<()> {
        if !self.on {
            return Ok(());
        }
        // Copied to the window together; the loop flushes once.
        for (x, y, w, h) in self.advance(s, now, false)? {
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
    fn frames_come_at_fifteen_a_second() {
        assert!(FRAME >= Duration::from_millis(50) && FRAME <= Duration::from_millis(70));
    }
}
