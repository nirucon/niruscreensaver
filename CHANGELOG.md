# Changelog

Releases before 0.18.0 are described in their GitHub release notes and the
git history.

## 0.34.0 (2026-12-19)

### Added

- haxxrain-calm: a steady line of the time away under the clock,
  `AFK 00:42` as in afkclock, counted from the last input as before, in
  the clock's font and a dimmer tone. It moves only with the logo and
  the clock as one block (every 150 seconds, burn-in protection), never on
  its own, and changes once a minute. With `reduced_motion` the scene
  now also wakes on the clock's minute and the line's minute, not only
  for the logo's move. NIRUKIT 0.16.0.

## 0.33.0 (2026-12-19)

### Changed

- **haxxrain-calm is the default scene.** A screensaver.toml without
  `scene` (or a new installation) now shows NIRUX haxxrain calm: the binary
  rain and the chrome NIRUX logo with the clock under it, moving every 150
  seconds, silent, the same look as NIRULOCK's default layout from 0.50.0.
  `clock`, the default until 0.32, is still there: `scene = "clock"`. A bad
  `scene` value now falls back to `haxxrain-calm`. `shuffle` keeps its
  default (`clock`, `photos`, `dark`). config.example.toml, the README and
  the tests follow (`tests/resource-check.sh` names `clock` for its
  spectrum and quote cases).

## 0.32.0 (2026-12-16)

### Added

- **The ready scene** (`scene = "ready"`, "NIRUX ready", also in
  `shuffle`): NIRULOCK's `ready` layout without the prompt, from NIRUKIT
  0.15.0 (`nirukit::retro::ready`). An 8-bit start screen that types `LIST`
  (a small program) and `RUN` once a minute: the time, the time away and
  the day's quote (the same all day, from `quotes`), then `READY.` and a
  blinking cursor. `[ready]` with the lock's keys (`palette`, `border`,
  `crt`, `logo`, `afk`, `banner`, `real_figures`), also through `--set`
  and `--settings`. Pixel-identical to the lock above its prompt, so the
  lock follows without a jump; with `follow_lock` it takes lock.toml's
  `[ready]`. Silent; only the changed text cells are drawn; with reduced
  motion the program appears at once once a minute.

- `follow_lock = false`: when true and NIRULOCK's layout has a matching
  scene (ascii-cava and ascii: `ascii`, demo: `c64`, hifi, board, noir,
  haxxrain, haxxrain-calm, afkclock, ready), the saver shows it with the lock's
  own table for it (`[afkclock]` or `[ready]` from lock.toml). Also `--set follow_lock`,
  `--settings` and `--config`.

## 0.31.0 (2026-12-16)

### Added

- **The afkclock scene** (`scene = "afkclock"`, "NIRUX afkclock"):
  NIRULOCK 0.48's afkclock layout without the prompt. A big segment clock in
  dim phosphor (scanlines, glow, faint unlit segments, the colon blinking
  once a second), the time away under it (`AFK 00:42`, from the last real
  input) and the chrome NIRUX logo above. Also in the shuffle list.
- `[afkclock]` in screensaver.toml: `style` (`vfd`, the default, `amber`,
  `flip` or `accent`) and `afk` (true). `niruscreensaver --set` takes
  `afkclock.style` and `afkclock.afk`, and `--settings` lists them for
  NIRULAUNCHER's Screensaver view.
- `src/afkclock.rs` is shared verbatim with NIRULOCK; `tests/twin-drift.sh`
  compares it as well as `src/runes.rs`.

### Performance

- Only what changes is drawn (the colon twice a second, the digits and the
  time away once a minute, a turning card for 0.42 s); still once a minute
  with `reduced_motion`. Private Xvfb 1920x1200, 25 % of a core, 3 x 20 s:
  afkclock 0.2 to 0.5 % CPU and 2.0 to 2.5 wakeups a second, at most one late
  frame; haxxrain-calm 2.6 to 3.9 % and 18 to 27, 30 to 86 late of 345.
  A minute with turning cards (flip, 65 s): 0.48 %, 18 card frames, 2 late.

## 0.30.0 (2026-12-15)

### Changed

- The hifi, board and noir scenes send their changed rectangles through
  MIT-SHM (NIRUKIT's `paint::Upload`); noir wakes about half as often (79 to
  50 a second) and the X server does less work. Without MIT-SHM (or with
  `NIRU_NO_SHM=1`) the old path, the same pixels.

## 0.29.0 (2026-12-15)

haxxrain smooth on a laptop's power saver, and `haxxrain-calm`. Built on
NIRUKIT 0.14.0.

- **haxxrain keeps its even 15 frames a second on a slow CPU** (a laptop
  on battery in its power saver), the same picture, the same frame rate:
  each frame is drawn one frame ahead and goes to the X server through
  shared memory (MIT-SHM); at its deadline only the copy to the screen is
  left. Without MIT-SHM (a remote display, `NIRU_NO_SHM=1`) the same
  pixels go the old way.
  Measured against 0.28.0 in a private Xvfb at 1920x1200 with the CPU held
  to a quarter of one core (3 x 20 s): frame interval standard deviation
  14.1 to 5.2 ms, frames later than 83 ms 92 to 0, CPU 13.6 to 9.3 %.
  Unthrottled: 2.3 to 1.3 ms, CPU 6.6 to 4.7 %, wakeups 43 to 16 a second.
  The frames are pixel for pixel those of 0.28.0.
- **`scene = "haxxrain-calm"`**: the same rain and chrome logo without the
  bands of text, the clock (HH:MM) under the logo, moving with it every
  150 seconds (burn-in protection). Silent. Also in `shuffle`.

## 0.28.0 (2026-12-14)

haxxrain texts. Built on NIRUKIT 0.13.0.

- **The rain and the decoded band spell NIRUX, A MINIMAL X11 DESKTOP, the
  clock (HH:MM) and the time away** ("AFK 17 MIN", from one hour
  "AFK 1 H 05 MIN"), counted from the last real input, not from when the
  screensaver started, so it reads at least the idle timeout. NIRUIDLE
  hands the moment over in `NIRU_LAST_INPUT`; without it the X server's
  idle time at the start is used.
- **The host name is gone from haxxrain**, from the bits and the bands.
  `show_hostname` is still accepted (other scenes use it) and ignored by
  `haxxrain`.

## 0.27.0 (2026-12-13)

NIRUX haxxrain, a new scene. Built on NIRUKIT 0.12.0.

- **`scene = "haxxrain"`.** NIRULOCK 0.44.0's `haxxrain` layout without the
  prompt: binary rain whose bits are the real ASCII of NIRUX, A MINIMAL X11
  DESKTOP, the time and the host name, in the theme's accent, behind the
  chrome NIRUX logo; now and then a band resolves into plain text in the
  NIRUX retro font, glides slowly sideways and dissolves back. The logo
  glints every twenty seconds and every 150 seconds dissolves into the rain
  and forms again elsewhere (burn-in protection). Silent; 15 frames a
  second, only the changed cells; nothing with the display off; still with
  `reduced_motion` (the logo jumps once a minute). It stays, kept still, on
  the battery saver. The host name shows in plain letters only with
  `show_hostname = true`.

## 0.26.0 (2026-12-12)

Nirufont is the screensaver's font, with the old fonts as fallback. Built on
NIRUKIT 0.11.0.

- **Nirufont.** The clock and text use Nirufont Mono when it is installed
  (NIRUKIT 0.11.0 puts it first in the suite's monospace pattern), else
  JetBrains Mono or DejaVu Sans Mono as before. The `cava` layout's quotes
  use Nirufont Sans. A `font_path` you set still wins, for the quotes too.
- **Hávamál in runes.** In the `clock` scene's `runic` layout a Hávamál
  stanza is carved in Nirufont Elderfuthark Carved, each line over the
  Latin line it spells, with the source below; a new stanza every five
  minutes of idle time, only stanzas that fit the screen. The stanzas are
  the `havamal-*` collections and `~/.config/niru/quotes.txt`. The clock
  moves down to make room. Without Nirufont Elderfuthark the stanza is
  plain Latin text and the old rune row stays when another runic font is
  installed. New key `quote_runes` (default true); false keeps the old
  runic layout. The ornament row now prefers Nirufont Elderfuthark Carved
  over Noto Sans Runic.
- The transliteration is NIRULOCK's (`src/runes.rs`, shared verbatim,
  `tests/twin-drift.sh` compares the two): the 24 Elder Futhark runes, Å Ä Ö
  and the Old Norse letters included, documented in the README.
- The tune line's note is Nirufont's `music-note` icon when the font has
  it, else `♪`, else none, as before.

## 0.25.2 (2026-12-11)

- **The ascii scene's banner sits on the same pixels as NIRULOCK's.** Each
  character is placed with NIRUKIT 0.10.1's pen positions (the pixels a
  whole row drawn at once lands on), not its column times an average
  advance, and a redraw (an exposure, a new tune) now draws each typed row
  whole, as the lock screen does; each typing step draws its row whole up
  to the new character too, so a glyph whose ink reaches into the next cell
  (DejaVu Sans Mono) looks the same either way. The cursor and the copied
  cells follow the same positions.
- `tests/ascii-repaint.sh` (CI): in a private Xvfb, at 1920x1080 with font
  size 22 and at 1366x768 with font size 13.7, with the default font and
  with DejaVu Sans Mono, the screen after the typing
  (with a redraw in the middle of it) must be pixel-identical to the screen
  after a full redraw.
- NIRUKIT 0.10.1.

## 0.25.1 (2026-12-10)

- **Bad values in screensaver.toml are named, and only they fall back.**
  One bad value stopped the screensaver from starting at all, the message
  did not show the value, and wrong types (a switch that is not true or
  false, minutes in quotes) were silently ignored. Now each key is checked
  on its own: a bad value keeps that key's default while the others apply,
  and the message names the key, the value and what is allowed, for example
  `scene = "aurora": must be clock, photos, ...`. The screensaver runs with
  the defaults for the bad keys and says so on stderr. `--config` exits 1
  when there is such a value (also for an unreadable file or broken TOML)
  and lists unknown keys as ignored; `--set` still refuses a bad value.
  `font_size` and `clock_size` accept whole numbers.
- Tests: `tests/config-check.sh` (CI) for `--config` and a screensaver with
  a bad value in its own Xvfb; config unit tests.

## 0.25.0 (2026-12-10)

- **Three new scenes**, shared with NIRULOCK 0.42.0's layouts through
  NIRUKIT 0.10.0:
  - `hifi`: a 1970s hi-fi rack whose VU needles follow the left and right
    channel from NIRUAUVI with real meter ballistics, with PEAK lamps and a
    cassette whose reels turn while music plays. Still in silence.
  - `board`: a split-flap departure board with the date, clock, now playing,
    the next meeting from NIRUBAR's calendars and a quote, falling in a
    short cascade when a row changes. Private by default: NIRULOCK's
    `[board] show_details` decides whether titles show.
  - `noir`: a 1940s film noir room in black and white with rain on the
    window, the blinds' stripes, a passing car's lights and a typed quote.
- All three are silent, may be listed in `shuffle`, and stay (still) under
  the battery saver.
- NIRUKIT 0.10.0.

## 0.24.0 (2026-12-10)

- **The NIRUAUVI spectrum is as smooth as CAVA's was, with less delay.**
  It is painted on an even 60 fps clock while music plays and moves through
  NIRUKIT's new glide (blur, adaptive settle, fast attack, gravity), placed
  on the audio's own time line. Frame to frame it moves less than CAVA did
  and a beat shows after about 40 ms (CAVA about 90 ms). New key
  `spectrum_smoothing`: `calm` (the default), `balanced` (more detail) or
  `direct` (least delay, about 27 ms). CAVA keeps its own smoothing.
- The bar colours blend between their tiers, so a bar at a tier's edge no
  longer flickers between two colours.
- The main loop waits with a timeout to the microsecond (`ppoll`), so the
  spectrum clock keeps its pace to a tenth of a millisecond.
- `tests/resource-check.sh` pins the fixture CAVA (an installed NIRUAUVI
  was preferred by `spectrum_source = "auto"` and failed the check).
- NIRUKIT 0.9.0.

## 0.23.0 (2026-12-10)

- **The spectrum can come from NIRUAUVI.** New `spectrum_source` key:
  `auto` (the default) uses NIRUAUVI's shared service when `niruauvi` is
  installed and CAVA otherwise; `niruauvi` and `cava` pin one. CAVA stays
  the fallback.
- NIRUKIT 0.8.0.

## 0.22.1 (2026-12-08)

- **The chosen scene runs on battery too** (owner decision 2026-12-08).
  Until now frugal mode (`_NIRUX_FRUGAL` = "1" on the root, set by NIRUWM
  on battery) always switched to the still `dark` scene. That is now
  opt-in: `battery_saver = true` in screensaver.toml (or
  `niruscreensaver --set battery_saver true`, or NIRUSETTINGS > Screensaver)
  brings the dark scene on battery back. The default is `false`: the
  chosen scene, with its motion and music, runs as on the charger.
  `--settings` and `--config` list the key. Without frugal mode nothing
  changes. `tests/resource-check.sh` checks both cases with the demo scene.

- Tests: every test that starts helpers (Xvfb, dbus-daemon, dbus-monitor,
  fixtures) runs in a process group of its own (`tests/pgroup.sh`, with
  setsid). When the test ends, fails or is interrupted, whatever is still
  in that group is ended, so a run leaves no orphans behind. Only that
  group is signalled.
- `tests/resource-check.sh` waits for conditions instead of fixed sleeps:
  Xvfb answering, the saver holding the input (its window has the focus,
  which it sets after the keyboard and pointer grabs), the start-up font
  lookups, the saver idle after the exposures, the window at its new size
  after a root resize, xev's window, and the "nirudemo is not installed"
  line. Each polls every 25 ms with a timeout. The checks are the same;
  the measurement windows (CAVA silence, quote-view wakeups, c64 CPU) keep
  their fixed lengths. A run takes about 36 s instead of 49 s on othala.
- The test's Xvfb display can be chosen: a third argument or
  `XVFB_DISPLAY` (default 95, as before).

## 0.22.0 (2026-12-07)

Needs NIRUKIT 0.6.0.

- **HiDPI.** The text and the clock grow with the suite's scale
  (`nirukit::look`): `NIRU_UI_SCALE` (0.75 to 2.5, `1` turns it off), else
  `ui_scale` at the top of `~/.config/niruwm/appearance.toml`, else
  `Xft.dpi` / 96. At scale 1 nothing changes.
- The font is found with the suite's one monospace pattern
  (`nirukit::look::MONO_PATTERN`).
- Any key still ends the screensaver: the suite's in-app key standard does
  not apply to it.

## 0.21.0 (2026-12-07)

- **Frugal mode.** When NIRUWM 0.40 (and later) sets the root property
  `_NIRUX_FRUGAL` to "1" (on battery, `[battery] frugal`), the screensaver
  shows the still `dark` scene with reduced motion. A `--preview` still shows
  the scene asked for. Without the property nothing changes.

## 0.20.0 (2026-12-07)

### Changed

- **The music shuffles by default** (owner decision 2026-12-07), like
  NIRULOCK's: `dark-sid`, `ascii-sid` and `c64-sid` play a random first
  tune and then every tune once per round. `shuffle = false` under
  `[pause_music]` in NIRULOCK's `lock.toml` (the table the saver already
  reads its music folder from) plays them in natural order, here and in
  the lock.
- **Built on NIRUKIT's `retro` feature.** The CAVA spectrum, the quote
  panel and collections, the audio detector, the pause-music player, the
  palette, the text renderer and the 8x8 pixel font, which were verbatim
  copies of NIRULOCK's, now come from NIRUKIT, shared with NIRULOCK. The
  twin check (`tests/twin-drift.sh`, `tests/nirulock-commit`) and the copied
  quote collections are gone: one tag in `Cargo.toml` pins the shared
  code. Nothing changes on screen: 27 golden images (the clock in its
  minimal, terminal, corner and cava layouts with quotes and a spectrum,
  dark, dark-sid, c64 and photos, in three palettes) match the 0.19.1 build,
  26 pixel for pixel and the spectrum shot within the jitter two 0.19.1 runs
  also show (0.02 % of the pixels). First frame 57.4 -> 57.3 ms (median of
  35 starts each), CAVA frame pacing the same (mean interval 34.2 to 36.9 ms
  either way, standard deviation 0.9 to 1.8 ms before and 0.7 to 1.2 ms
  after), binary 2 136 624 -> 2 184 080 bytes
  (+2.2 %, inlining across the crate boundary).
- Building from source needs Rust 1.85 (NIRUKIT's minimum; Debian 13 ships
  it), up from 1.75.

## 0.19.1 (2026-12-06)

### Changed

- The NIRULOCK twins follow NIRULOCK 0.35.0, pinned by commit
  (`tests/nirulock-commit`, 6588a1718c97) instead of a release tag: the
  pinned tag v0.29.0 had been pruned, so `tests/twin-drift.sh` failed.
  `tests/twin-drift.sh` now refuses anything but a full commit SHA.
- `dark-sid`, `ascii-sid` and `c64-sid` name an audio file by its `TITLE`
  and `ARTIST` tags when the artist is not NIRUX ("Gymnopedie No. 1  ·  Erik
  Satie" instead of the file name), as NIRULOCK does.
- The music folder scan reads directory entries only and stops after
  1.5 seconds or 150 000 tunes, so a whole HVSC tree starts quickly.
- `shuffle = true` in NIRULOCK's `[pause_music]` shuffles the screensaver's
  tunes too. Without it they keep their natural order (NIRULOCK itself now
  shuffles by default).

## 0.19.0 (2026-11-26)

### Added

- **`c64` and `c64-sid`, new scenes: NIRUX as a Commodore 64 demo.** Each
  monitor gets a 320x200 C64 screen in a border that reaches its edges, at
  the largest whole scale with sharp pixels, centred to the pixel. A short
  BASIC boot (`LOAD"NIRUX",8,1`, loading stripes in the border) leads into
  three parts that loop, 24 seconds each, with the border closing over the
  screen between them: NIRUX (raster bars in the border, a bouncing and
  stretching NIRUX logo, a DYCP scroller with greetings and the time,
  mirrored in water), BIFROST (a rotating dot sphere among 24 balls on a
  Lissajous path, the Elder Futhark runes for NIRUX, rainbow bars) and
  YGGDRASIL (the world tree before a dithered character plasma, the time in
  the lower border). Only the sixteen C64 colours are used, picked by the
  theme's accent and text colour. `c64` is silent; `c64-sid` plays the
  pause music like `dark-sid`, shows the tune in the upper border and pulses
  the effects on the beat. About 2 % of one core at 1080p: frames are drawn
  in C64 pixels, only changed rows are sent (MIT-SHM where possible) and the
  X server scales them with RENDER. Nothing is drawn with the display off;
  `reduced_motion` shows a still part that changes every minute. Without
  RENDER it falls back to `dark`. Both are in `--list`, `--set scene`,
  `--preview` and can be added to `shuffle`; they are not in the default
  shuffle list.

### Changed

- `install.sh` installs 0.19.0 by default (it still named 0.13.1).

## 0.18.0 (2026-11-21)

### Added

- **`demo`, a new scene.** A realtime demoscene demo by NIRUDEMO on every
  monitor: the saver puts a black window on each one and starts
  `nirudemo --into 0xWINDOW --loop --silent` for it. The saver keeps the
  keyboard and pointer grabs, so any key or click ends it as before, and
  NIRUDEMO never gets input. NIRUDEMO runs in its own process group with no
  input or output, dies with the saver (`PR_SET_PDEATHSIG`) and is stopped
  (TERM, then KILL) when the saver ends or the display goes off. Without
  `nirudemo`, or when it exits within 2 seconds, that monitor shows `dark`
  instead. The scene is silent. `--list`, `--set scene demo`,
  `--preview demo` and `--shuffle add demo` know it; it is not in the
  default shuffle list.
- `visual = "music"` (from NIRULOCK 0.28.0): the spectrum while music plays,
  otherwise nothing.

### Changed

- **`dark-sid` and `ascii-sid` play NIRUX's own music by default.** The
  shared player (NIRULOCK 0.29.0) reads `~/.local/share/nirux/music`, where
  NIRUX installs eleven original SID-style chiptunes, unless NIRULOCK's
  `[pause_music] folder` says otherwise (`folder = "~/Music/SID"` for a SID
  collection). The folder may hold `.sid` tunes and `.ogg`, `.oga`, `.opus`,
  `.flac` or `.wav` files, mixed; audio files play with `pw-play`, `ffplay`
  or `mpv`. The tune line reads `♪ Ginnungagap  ·  NIRUX 1`.
- The NIRULOCK twins follow NIRULOCK 0.29.0 (`tests/nirulock-tag`).
