//! Shared rendering for NIRUSCREENSAVER and NIRULOCK.
//!
//! Both programs draw the same screen: hostname, a large clock and, while
//! idle, how long the machine has been away. They differ only in what they do
//! with input, which is why the drawing lives here and the input policy does
//! not.
//!
//! The text renderer and the parts shared verbatim with NIRULOCK (CAVA,
//! palette, quotes, the pause-music player) come from NIRUKIT's `retro`
//! feature. This file and NIRULOCK's `src/core.rs` differ on purpose in input
//! handling (this saver grabs in `Surface::new`, the lock grabs separately),
//! resize and the away text, but the window properties (opacity hint,
//! `WM_CLASS`) must stay in step: port a fix to both.

use x11rb::{
    connection::Connection,
    protocol::{randr::ConnectionExt as _, xproto::*},
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

pub use nirukit::retro::text::TextRenderer;

/// Hostname without the domain, or `unknown`.
pub fn hostname() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .unwrap_or_else(|| "unknown".into())
}

/// Clock text: ISO date and `hh:mm`, Swedish order, English locale.
pub fn clock_text(now: chrono::DateTime<chrono::Local>) -> String {
    format!("{}  {}", now.format("%Y-%m-%d"), now.format("%H:%M"))
}

/// "away for 1 h 04 min" style text for the idle counter.
pub fn away_text(seconds: u64) -> String {
    let minutes = seconds / 60;
    let hours = minutes / 60;
    let rest = minutes % 60;
    if hours == 0 {
        format!("away for {rest} min")
    } else {
        format!("away for {hours} h {rest:02} min")
    }
}

/// What the saver window covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// The whole root window, every monitor: the idle screensaver.
    All,
    /// One monitor (the focused one, else the one under the pointer, else
    /// the primary): `--preview`, so the other screens stay visible.
    One,
}

/// A monitor rectangle in root coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
    pub primary: bool,
}

impl Area {
    fn contains(&self, (px, py): (i16, i16)) -> bool {
        let (px, py) = (i32::from(px), i32::from(py));
        let (x, y) = (i32::from(self.x), i32::from(self.y));
        px >= x && py >= y && px < x + i32::from(self.width) && py < y + i32::from(self.height)
    }
}

/// The monitor a one-monitor preview uses: the one holding the centre of the
/// focused window, else the one under the pointer, else the primary, else the
/// first. `None` without monitors, which means "cover the root".
pub fn choose_area(
    monitors: &[Area],
    focus: Option<(i16, i16)>,
    pointer: Option<(i16, i16)>,
) -> Option<Area> {
    let at = |p: Option<(i16, i16)>| p.and_then(|p| monitors.iter().find(|m| m.contains(p)));
    at(focus)
        .or_else(|| at(pointer))
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first())
        .copied()
}

/// The active RandR monitors, or none when RandR 1.5 is unavailable.
fn monitors(c: &RustConnection, root: Window) -> Vec<Area> {
    let Some(reply) = c
        .randr_get_monitors(root, true)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
    else {
        return Vec::new();
    };
    reply
        .monitors
        .iter()
        .filter(|m| m.width > 0 && m.height > 0)
        .map(|m| Area {
            x: m.x,
            y: m.y,
            width: m.width,
            height: m.height,
            primary: m.primary,
        })
        .collect()
}

/// Where the saver draws its content inside a window at (`x`, `y`) of
/// `width` x `height`: one area per monitor, in window coordinates, so the
/// clock and the panel sit in the middle of every screen and never across the
/// seam between two. A monitor inside another one (a mirrored, smaller
/// output) adds nothing. Without monitors, or for a one-monitor preview, the
/// whole window is the one area.
pub fn content_areas(
    monitors: &[Area],
    coverage: Coverage,
    (x, y, width, height): (i16, i16, u16, u16),
) -> Vec<Area> {
    let whole = Area {
        x: 0,
        y: 0,
        width,
        height,
        primary: true,
    };
    if coverage == Coverage::One {
        return vec![whole];
    }
    let (wx, wy) = (i32::from(x), i32::from(y));
    let (ww, wh) = (i32::from(width), i32::from(height));
    let mut clipped: Vec<Area> = monitors
        .iter()
        .filter_map(|m| {
            let left = (i32::from(m.x) - wx).max(0);
            let top = (i32::from(m.y) - wy).max(0);
            let right = (i32::from(m.x) - wx + i32::from(m.width)).min(ww);
            let bottom = (i32::from(m.y) - wy + i32::from(m.height)).min(wh);
            (right > left && bottom > top).then(|| Area {
                x: left as i16,
                y: top as i16,
                width: (right - left) as u16,
                height: (bottom - top) as u16,
                primary: m.primary,
            })
        })
        .collect();
    let inside = |a: &Area, b: &Area| {
        a.x >= b.x
            && a.y >= b.y
            && i32::from(a.x) + i32::from(a.width) <= i32::from(b.x) + i32::from(b.width)
            && i32::from(a.y) + i32::from(a.height) <= i32::from(b.y) + i32::from(b.height)
    };
    let mut areas: Vec<Area> = Vec::new();
    // Largest first, so a mirrored smaller output falls inside the larger one.
    clipped.sort_by_key(|a| std::cmp::Reverse(u32::from(a.width) * u32::from(a.height)));
    for a in clipped {
        if !areas.iter().any(|b| inside(&a, b)) {
            areas.push(a);
        }
    }
    // Reading order: top to bottom, then left to right.
    areas.sort_by_key(|a| (a.y, a.x));
    if areas.is_empty() {
        areas.push(whole);
    }
    areas
}

/// Centre of the window manager's active window, in root coordinates.
fn focus_centre(c: &RustConnection, root: Window) -> Option<(i16, i16)> {
    let atom = |name: &[u8]| Some(c.intern_atom(false, name).ok()?.reply().ok()?.atom);
    let active = atom(b"_NET_ACTIVE_WINDOW")?;
    let reply = c
        .get_property(false, root, active, AtomEnum::WINDOW, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    let win = reply.value32()?.next().filter(|w| *w != x11rb::NONE)?;
    let geometry = c.get_geometry(win).ok()?.reply().ok()?;
    let origin = c
        .translate_coordinates(win, root, 0, 0)
        .ok()?
        .reply()
        .ok()?;
    let half = |v: u16| i16::try_from(v / 2).unwrap_or(i16::MAX);
    Some((
        origin.dst_x.saturating_add(half(geometry.width)),
        origin.dst_y.saturating_add(half(geometry.height)),
    ))
}

/// The rectangle a surface with `coverage` should occupy right now.
fn target_area(c: &RustConnection, screen: &Screen, coverage: Coverage) -> Area {
    let root = Area {
        x: 0,
        y: 0,
        width: screen.width_in_pixels,
        height: screen.height_in_pixels,
        primary: true,
    };
    if coverage == Coverage::All {
        return root;
    }
    let pointer = c
        .query_pointer(screen.root)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .map(|p| (p.root_x, p.root_y));
    choose_area(
        &monitors(c, screen.root),
        focus_centre(c, screen.root),
        pointer,
    )
    .unwrap_or(root)
}

/// Frugal mode: NIRUWM's session daemon sets the root property
/// `_NIRUX_FRUGAL` to "1" on battery. The atom is only looked up, never
/// created; without a display or the property this is false.
pub fn frugal_on() -> bool {
    let Ok((c, screen)) = x11rb::connect(None) else {
        return false;
    };
    let root = c.setup().roots[screen].root;
    let Some(atom) = c
        .intern_atom(true, b"_NIRUX_FRUGAL")
        .ok()
        .and_then(|r| r.reply().ok())
        .map(|r| r.atom)
        .filter(|a| *a != 0)
    else {
        return false;
    };
    c.get_property(false, root, atom, AtomEnum::ANY, 0, 1)
        .ok()
        .and_then(|r| r.reply().ok())
        .is_some_and(|r| r.value == b"1")
}

/// A full-screen override-redirect window and the resources to draw on it.
pub struct Surface {
    pub c: RustConnection,
    pub screen_num: usize,
    pub coverage: Coverage,
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
    pub depth: u8,
    pub win: Window,
    /// Where content is drawn: one area per monitor, in window coordinates.
    pub areas: Vec<Area>,
    pub gc: Gcontext,
    /// Off-screen copy: every frame is composed here and copied once, so the
    /// screen never shows a half-drawn frame.
    pub back: Pixmap,
}

impl nirukit::retro::Surface for Surface {
    fn conn(&self) -> &RustConnection {
        &self.c
    }
    fn gc(&self) -> Gcontext {
        self.gc
    }
    fn back(&self) -> Pixmap {
        self.back
    }
    fn depth(&self) -> u8 {
        self.depth
    }
}

impl Surface {
    pub fn new(name: &str, coverage: Coverage) -> crate::Result<Self> {
        let (c, screen_num) = x11rb::connect(None)?;
        let screen = &c.setup().roots[screen_num];
        let area = target_area(&c, screen, coverage);
        let (x, y, width, height) = (area.x, area.y, area.width, area.height);
        let depth = screen.root_depth;
        let win = c.generate_id()?;
        let gc = c.generate_id()?;
        let back = c.generate_id()?;
        c.create_window(
            depth,
            win,
            screen.root,
            x,
            y,
            width,
            height,
            0,
            WindowClass::INPUT_OUTPUT,
            screen.root_visual,
            &CreateWindowAux::new()
                // Override redirect: no window manager involvement, so the
                // screen cannot be moved, resized or covered.
                .override_redirect(1)
                // Opaque black, never 0. A pixel value of 0 means "transparent"
                // on a 32-bit visual, which made the idle screen see-through
                // and showed the desktop behind it.
                .background_pixel(0x000000)
                .event_mask(EventMask::EXPOSURE | EventMask::KEY_PRESS | EventMask::BUTTON_PRESS),
        )?;
        // CopyArea must not generate GraphicsExpose/NoExposure events. Every
        // CAVA frame copies a rectangle; leaving exposures enabled made the
        // event loop spin at hundreds of frames per second.
        c.create_gc(gc, win, &CreateGCAux::new().graphics_exposures(0))?;
        c.create_pixmap(depth, back, screen.root, width, height)?;
        c.change_property8(
            PropMode::REPLACE,
            win,
            c.intern_atom(false, b"_NET_WM_NAME")?.reply()?.atom,
            c.intern_atom(false, b"UTF8_STRING")?.reply()?.atom,
            name.as_bytes(),
        )?;
        // A compositor must not dim the idle screen. picom applies a default
        // opacity to frames of clients it does not know, and a window at 90%
        // opacity shows the desktop through it, which also defeats the
        // burn-in purpose. Asking for full opacity by name is the only thing a
        // compositor is obliged to honour, and a window class gives it a
        // stable name to match rules on. Same properties as NIRULOCK.
        c.change_property32(
            PropMode::REPLACE,
            win,
            c.intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?
                .reply()?
                .atom,
            AtomEnum::CARDINAL,
            &[u32::MAX],
        )?;
        c.change_property8(
            PropMode::REPLACE,
            win,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            format!("{name}\0{name}\0").as_bytes(),
        )?;
        c.map_window(win)?;
        // Stacking changes of other windows: the window manager raises its
        // bars above everything on each arrange, override-redirect windows
        // included, and a screensaver with the bars on top of it is not one.
        c.change_window_attributes(
            screen.root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY),
        )?;
        let areas = content_areas(&monitors(&c, screen.root), coverage, (x, y, width, height));
        c.randr_select_input(
            screen.root,
            x11rb::protocol::randr::NotifyMask::SCREEN_CHANGE
                | x11rb::protocol::randr::NotifyMask::CRTC_CHANGE
                | x11rb::protocol::randr::NotifyMask::OUTPUT_CHANGE
                | x11rb::protocol::randr::NotifyMask::RESOURCE_CHANGE,
        )?;
        // Hide the pointer. A glyph cursor with no glyph still drew one pixel,
        // so this is a cursor built from an empty pixmap, which is invisible.
        let blank = c.generate_id()?;
        let shape = c.generate_id()?;
        c.create_pixmap(1, shape, screen.root, 1, 1)?;
        c.create_cursor(blank, shape, shape, 0, 0, 0, 0, 0, 0, 0, 0)?;
        c.change_window_attributes(win, &ChangeWindowAttributesAux::new().cursor(blank))?;
        c.free_cursor(blank)?;
        c.free_pixmap(shape)?;

        // Take the keyboard and the pointer. Without this every key press went
        // to the application underneath, and typing a password meant typing
        // into an editor. The grab also stops clicks from reaching anything
        // else while the screen is covered.
        let keyboard = c
            .grab_keyboard(
                true,
                win,
                x11rb::CURRENT_TIME,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
            )?
            .reply()?;
        if keyboard.status != GrabStatus::SUCCESS {
            return Err(format!("cannot grab the keyboard: {:?}", keyboard.status).into());
        }
        let pointer = c
            .grab_pointer(
                true,
                win,
                EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                x11rb::NONE,
                x11rb::NONE,
                x11rb::CURRENT_TIME,
            )?
            .reply()?;
        if pointer.status != GrabStatus::SUCCESS {
            let _ = c.ungrab_keyboard(x11rb::CURRENT_TIME);
            return Err(format!("cannot grab the pointer: {:?}", pointer.status).into());
        }
        c.set_input_focus(InputFocus::PARENT, win, x11rb::CURRENT_TIME)?;
        c.flush()?;
        Ok(Self {
            c,
            screen_num,
            coverage,
            x,
            y,
            width,
            height,
            depth,
            win,
            areas,
            gc,
            back,
        })
    }

    /// Raise the saver above every other window when something went over it.
    ///
    /// Only restacks when it is not already the top child: restacking in
    /// answer to its own ConfigureNotify would otherwise feed itself.
    pub fn keep_on_top(&self) -> crate::Result<()> {
        let root = self.c.setup().roots[self.screen_num].root;
        let children = self.c.query_tree(root)?.reply()?.children;
        if children.last() != Some(&self.win) {
            self.c.configure_window(
                self.win,
                &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
            )?;
            self.c.flush()?;
        }
        Ok(())
    }

    /// Fill the backing pixmap with a solid colour.
    pub fn clear(&self, colour: u32) -> crate::Result<()> {
        self.c
            .change_gc(self.gc, &ChangeGCAux::new().foreground(colour))?;
        self.c.poly_fill_rectangle(
            self.back,
            self.gc,
            &[Rectangle {
                x: 0,
                y: 0,
                width: self.width,
                height: self.height,
            }],
        )?;
        Ok(())
    }

    /// Follow a root resize or output change and keep full-screen coverage.
    /// Returns true when the window or the per-monitor areas changed.
    ///
    /// The window and backing pixmap are resized atomically as seen by the
    /// user: one configure request, then a fresh pixmap and a full redraw.
    pub fn resize(&mut self) -> crate::Result<bool> {
        let root = self.c.setup().roots[self.screen_num].root;
        let geometry = self.c.get_geometry(root)?.reply()?;
        let (x, y, width, height) = if self.coverage == Coverage::All {
            (0, 0, geometry.width, geometry.height)
        } else {
            // The cached setup holds the size at connect time; the live root
            // geometry is the fallback when the monitor list is empty.
            let mut screen = self.c.setup().roots[self.screen_num].clone();
            screen.width_in_pixels = geometry.width;
            screen.height_in_pixels = geometry.height;
            let a = target_area(&self.c, &screen, self.coverage);
            (a.x, a.y, a.width, a.height)
        };
        let areas = content_areas(
            &monitors(&self.c, root),
            self.coverage,
            (x, y, width, height),
        );
        if (x, y, width, height) == (self.x, self.y, self.width, self.height) {
            // Same window, but the monitors may have moved inside it.
            if areas == self.areas {
                return Ok(false);
            }
            self.areas = areas;
            return Ok(true);
        }
        self.areas = areas;
        self.c.configure_window(
            self.win,
            &ConfigureWindowAux::new()
                .x(i32::from(x))
                .y(i32::from(y))
                .width(u32::from(width))
                .height(u32::from(height))
                .stack_mode(StackMode::ABOVE),
        )?;
        self.c.free_pixmap(self.back)?;
        let back = self.c.generate_id()?;
        self.c
            .create_pixmap(self.depth, back, root, width, height)?;
        self.back = back;
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
        self.c
            .set_input_focus(InputFocus::PARENT, self.win, x11rb::CURRENT_TIME)?;
        self.c.flush()?;
        Ok(true)
    }

    /// Copy only one rectangle from the backing pixmap to the screen.
    pub fn present_rect(&self, x: i16, y: i16, width: u16, height: u16) -> crate::Result<()> {
        self.c
            .copy_area(self.back, self.win, self.gc, x, y, x, y, width, height)?;
        self.c.flush()?;
        Ok(())
    }

    /// Release the keyboard and pointer grabs.
    pub fn release_input(&self) -> crate::Result<()> {
        self.c.ungrab_keyboard(x11rb::CURRENT_TIME)?;
        self.c.ungrab_pointer(x11rb::CURRENT_TIME)?;
        self.c.flush()?;
        Ok(())
    }

    /// Copy the backing pixmap to the screen in one request.
    pub fn present(&self) -> crate::Result<()> {
        self.c.copy_area(
            self.back,
            self.win,
            self.gc,
            0,
            0,
            0,
            0,
            self.width,
            self.height,
        )?;
        self.c.flush()?;
        Ok(())
    }
}

/// Pick a monospace font: an explicit path, then fontconfig, then common paths.
pub fn find_font(explicit: Option<&str>) -> String {
    if let Some(p) = explicit {
        if std::path::Path::new(p).is_file() {
            return p.to_string();
        }
    }
    if let Ok(out) = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", nirukit::look::MONO_PATTERN])
        .output()
    {
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).to_string();
            if std::path::Path::new(&path).is_file() {
                return path;
            }
        }
    }
    for candidate in [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/dejavu-fonts-ttf/DejaVuSansMono.ttf",
    ] {
        if std::path::Path::new(candidate).is_file() {
            return candidate.to_string();
        }
    }
    String::new()
}

/// The file of a Nirufont family, only when fontconfig really has that
/// family: `fc-match` always answers with some font, and anything but the
/// asked family means Nirufont is not installed.
fn nirufont_file(pattern: &str, family: &str) -> Option<String> {
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{family}\n%{file}", pattern])
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (families, path) = text.split_once('\n')?;
    families
        .split(',')
        .any(|f| f.trim() == family)
        .then(|| path.trim().to_string())
        .filter(|path| std::path::Path::new(path).is_file())
}

/// Nirufont Sans for the quotes and the runic layout's transliteration, when
/// installed. Without Nirufont they stay in the theme's monospace font, as
/// before.
pub fn find_sans_font() -> Option<String> {
    nirufont_file(nirukit::look::SANS_PATTERN, "Nirufont Sans")
}

/// Nirufont Elderfuthark Carved, the runes the `runic` layout carves the
/// Hávamál stanzas in, when installed.
pub fn find_carved_font() -> Option<String> {
    nirufont_file(
        nirukit::look::RUNES_CARVED_PATTERN,
        "Nirufont Elderfuthark Carved",
    )
}

/// Pick an optional runic font: `rune_font_path`, Nirufont Elderfuthark
/// Carved, then Noto Sans Runic. The lock/saver never requires one: if it is
/// missing, the runic layout simply omits the ornament rather than drawing
/// missing-glyph boxes.
pub fn find_rune_font(explicit: Option<&str>) -> Option<String> {
    if let Some(path) = explicit {
        if std::path::Path::new(path).is_file() {
            return Some(path.to_string());
        }
    }
    if let Some(path) = find_carved_font() {
        return Some(path);
    }
    if let Ok(out) = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", "Noto Sans Runic:style=Regular"])
        .output()
    {
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).to_string();
            if std::path::Path::new(&path).is_file() {
                return Some(path);
            }
        }
    }
    for candidate in [
        "/usr/share/fonts/truetype/noto/NotoSansRunic-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansRunic-Regular.ttf",
    ] {
        if std::path::Path::new(candidate).is_file() {
            return Some(candidate.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nirufont_lookups_never_name_another_family() {
        // With or without Nirufont (CI has none): a path is only returned
        // for the asked family, and it exists.
        for path in [find_sans_font(), find_carved_font()].into_iter().flatten() {
            assert!(std::path::Path::new(&path).is_file());
            assert!(path.contains("Nirufont"), "{path}");
        }
        assert_eq!(nirufont_file("No Such Font Family 9", "No Such"), None);
    }

    #[test]
    fn away_text_formats_hours_and_minutes() {
        assert_eq!(away_text(0), "away for 0 min");
        assert_eq!(away_text(59), "away for 0 min");
        assert_eq!(away_text(12 * 60), "away for 12 min");
        assert_eq!(away_text(64 * 60), "away for 1 h 04 min");
        assert_eq!(away_text(3 * 3600 + 5 * 60), "away for 3 h 05 min");
    }

    #[test]
    fn clock_is_iso_without_weekday() {
        let now = chrono::Local::now();
        let t = clock_text(now);
        assert_eq!(t.len(), 17);
        assert!(!t.contains("lör"));
    }

    #[test]
    fn preview_picks_focus_then_pointer_then_primary() {
        let upper = Area {
            x: 0,
            y: 0,
            width: 2560,
            height: 1440,
            primary: false,
        };
        let lower = Area {
            y: 1440,
            primary: true,
            ..upper
        };
        let both = [upper, lower];
        assert_eq!(
            choose_area(&both, Some((100, 100)), Some((5, 2000))),
            Some(upper)
        );
        assert_eq!(choose_area(&both, None, Some((5, 2000))), Some(lower));
        assert_eq!(
            choose_area(&both, Some((-5, -5)), Some((5, 1439))),
            Some(upper)
        );
        assert_eq!(choose_area(&both, None, None), Some(lower));
        let no_primary = [
            upper,
            Area {
                primary: false,
                ..lower
            },
        ];
        assert_eq!(choose_area(&no_primary, None, None), Some(upper));
        assert_eq!(choose_area(&[], Some((0, 0)), None), None);
    }

    #[test]
    fn content_sits_on_every_monitor_not_across_the_seam() {
        let a = |x: i16, y: i16, width: u16, height: u16| Area {
            x,
            y,
            width,
            height,
            primary: false,
        };
        // Two screens stacked (othala): one area each, top first.
        let stacked = [a(0, 1440, 2560, 1440), a(0, 0, 2560, 1440)];
        assert_eq!(
            content_areas(&stacked, Coverage::All, (0, 0, 2560, 2880)),
            vec![a(0, 0, 2560, 1440), a(0, 1440, 2560, 1440)]
        );
        // Side by side with different sizes.
        let side = [a(1920, 0, 2560, 1440), a(0, 360, 1920, 1080)];
        assert_eq!(
            content_areas(&side, Coverage::All, (0, 0, 4480, 1440)),
            vec![a(1920, 0, 2560, 1440), a(0, 360, 1920, 1080)]
        );
        // A mirrored smaller output adds nothing.
        let mirrored = [a(0, 0, 1920, 1080), a(0, 0, 2560, 1440)];
        assert_eq!(
            content_areas(&mirrored, Coverage::All, (0, 0, 2560, 1440)),
            vec![a(0, 0, 2560, 1440)]
        );
        // No monitors, or a preview: the whole window.
        let whole = Area {
            primary: true,
            ..a(0, 0, 800, 600)
        };
        assert_eq!(
            content_areas(&[], Coverage::All, (0, 0, 800, 600)),
            vec![whole]
        );
        assert_eq!(
            content_areas(&stacked, Coverage::One, (0, 1440, 800, 600)),
            vec![whole]
        );
    }
}
