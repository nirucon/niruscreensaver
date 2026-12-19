# NIRUSCREENSAVER

Small X11 idle screen: a clock with a themed CAVA spectrum or quotes, a photo slide show, a dark screen with NIRUX's own chiptune soundtrack, or a realtime demoscene demo.

**Status: beta** · Part of the [NIRUX](https://github.com/nirucon/nirux) suite · [MIT License](LICENSE)

![NIRUSCREENSAVER](docs/screenshots/main.png)

## About

NIRUSCREENSAVER is the first step of the NIRUX idle ladder: after a while
without input, `niruidle` (from NIRUWM) shows it, and later NIRULOCK takes
over. It covers every screen with an opaque, calm composition in the active
NIRUX theme: the date, a large clock, how long you have been
away and, while music plays, a live CAVA spectrum with the playing track.
When it is quiet it shows quotes from Hávamál or the Stoics instead.

It is deliberately **not a lock**: any key or click dismisses it. Locking is
NIRULOCK's job.

## Features

- Sixteen scenes: `haxxrain-calm` (default since 0.33.0), `clock`, `photos`, `dark`, `dark-sid`, `ascii`,
  `ascii-sid`, `demo`, `c64`, `c64-sid`, `hifi`, `board`, `noir`, `haxxrain`, `afkclock`, `ready` and `shuffle`, chosen in `screensaver.toml`, with `niruscreensaver --set scene
  NAME` or in the launcher (NIRUX Settings, then Screensaver).
- Five clock layouts: `cava` (default), `minimal`, `terminal`, `runic` and `corner`.
- `visual = "auto"`: the CAVA spectrum only while music plays, otherwise a
  quote that changes every minute.
- Artist and title of the playing MPRIS track under the spectrum
  (`show_media`).
- The dismissing key or click is swallowed, so it never reaches the window
  underneath; pointer motion does not dismiss unless you ask for it.
- Full opacity even under picom, a 300 ms fade-in (off with
  `reduced_motion`) and full coverage across output changes.
- Power-aware: with the display off or in silence, CAVA, `playerctl` and the
  spectrum repaint stop completely.
- Shares its CAVA, audio-detection, music player, quote code and quote
  collections verbatim with NIRULOCK.

## Requirements

- Debian, Arch or Void Linux (glibc), x86_64, with X11.
- Optional: [CAVA](https://github.com/karlstav/cava) for the spectrum;
  for `dark-sid`, `ascii-sid` and `c64-sid` one of `pw-play` (PipeWire), `ffplay` or
  `mpv` for NIRUX's music and other audio files, and `sidplayfp` for `.sid`
  tunes (Debian and Void `sidplayfp`, Arch from the AUR); NIRUDEMO
  (`nirudemo`, installed by NIRUX) for `demo`; PipeWire (`pipewire-pulse`)
  or PulseAudio for music detection, `playerctl` for the track line,
  Nirufont (installed by NIRUX) for the text, the quotes and the `runic`
  layout's carved Hávamál stanza (another runic font gives only its
  ornament row).
- Building from source: Rust 1.85 or newer, a C linker, fontconfig and a
  monospace font.

## Installation

### With NIRUX

NIRUSCREENSAVER is a core component. `nirux install` installs it and
`nirux update` keeps it current. See the
[NIRUX README](https://github.com/nirucon/nirux#installation).

### Standalone

```sh
git clone https://github.com/nirucon/niruscreensaver
cd niruscreensaver
./install.sh
```

The released binary goes to `~/.local/bin`.

| Option | Effect |
|---|---|
| `--build` | Build from this checkout instead of downloading |
| `--check` | Verify what is installed |
| `--prefix DIR` | Install under `DIR` instead of `~/.local` |
| `--uninstall` | Remove what the installer installed |

NIRUX-owned binaries are maintained with `nirux update`.

## Usage

```sh
niruscreensaver             # show it now, on every monitor
niruscreensaver --preview   # preview it on one monitor (focused, else primary)
niruscreensaver --preview demo   # preview a scene without choosing it
niruscreensaver --config    # print the effective settings; exit 1 on a bad value
niruscreensaver --list      # the scenes, the chosen one and the shuffle list
niruscreensaver --settings  # the settings the launcher's Screensaver view shows
niruscreensaver --set scene photos         # change one setting, comments kept
niruscreensaver --set afkclock.style flip  # a key in a table: TABLE.KEY
niruscreensaver --shuffle toggle dark-sid  # add or remove a scene from shuffle
niruscreensaver --version
```

`--preview` covers only the monitor with the focused window (else the one
under the pointer, else the primary), so the other screens stay usable for
comparison. `niructl screensaver` shows it from the session on every monitor, and `niruidle` starts it
automatically after the idle timeout. With several monitors the layout is
drawn in the middle of each one, never across the seam between two, and the
saver stays above the bars and every other window. Any key or click dismisses it. In NIRUX,
`nirux manual screensaver` covers the idle ladder and every setting.

### Scenes

| Scene | Shows |
|---|---|
| `clock` | The default before 0.33.0. The clock in one of the layouts below, with the spectrum or a quote |
| `photos` | The pictures in `photos_folder` (default `~/Pictures/Wallpapers/NIRU`, the NIRUX wallpapers), each for `photos_seconds`, drifting slowly and crossfading, with a small clock on a soft shade in the corner |
| `dark` | Black, with only the line "NIRUX - A MINIMAL X11 DESKTOP" gliding slowly across each screen and bouncing off its edges, so no pixel stays lit |
| `dark-sid` | As `dark`, with the NIRUX music (or the tunes in NIRULOCK's `[pause_music]` folder) and the tune under the line |
| `ascii` | "NIRUX ascii": black, with a large NIRUX banner in ASCII and "A MINIMAL X11 DESKTOP" under it, centred and sized for each screen. The banner takes the theme's accent colour (the text colour when the accent is too dark to read on black). It is typed out one character at a time behind a block cursor that blinks once a second when the text is done; after a minute it is erased backwards, the screen stays black for a few seconds, and it is typed again, shifted a little from the centre |
| `ascii-sid` | As `ascii`, with the music like `dark-sid` and the tune under the text |
| `demo` | A realtime demoscene demo by NIRUDEMO on each screen, silent. Without NIRUDEMO the screen shows `dark` |
| `c64` | NIRUX as a Commodore 64 demo on each screen, silent: a short BASIC boot with loading stripes, then three parts in a loop (a bouncing NIRUX logo over raster bars with a DYCP scroller that carries the time, a dot sphere among Lissajous balls under the runes for NIRUX, and Yggdrasil before a character plasma), in the sixteen C64 colours picked by the theme |
| `c64-sid` | As `c64`, with the music like `dark-sid`, the tune in the upper border and the effects pulsing on the beat |
| `hifi` | A 1970s hi-fi rack (shared with NIRULOCK's `hifi` layout): two VU needles follow the left and right channel from NIRUAUVI with real meter ballistics, PEAK lamps light on loud peaks and the cassette's reels turn while music plays; still in silence, the needles rest without NIRUAUVI; the clock below |
| `board` | A split-flap departure board (NIRULOCK's `board`): the date and clock, NOW PLAYING, NEXT (the next meeting from NIRUBAR's calendars) and a quote, the letters falling in a short cascade when a row changes; private like the lock's: NIRULOCK's `[board] show_details` decides whether titles show; silent |
| `noir` | A 1940s film noir room in black and white (NIRULOCK's `noir`): rain runs down the window, the blinds throw their stripes, a passing car's lights sweep across now and then, a quote is typed out on the wall, film grain and a vignette; the clock below; silent |
| `haxxrain` | NIRUX haxxrain (NIRULOCK's `haxxrain` without the prompt): binary rain whose bits are real ASCII (NIRUX, A MINIMAL X11 DESKTOP, the clock, the time away such as AFK 17 MIN counted from the last input) in the theme's accent behind the chrome NIRUX logo; now and then a band resolves into plain text in the retro font that glides by; the logo dissolves into the rain and forms again elsewhere every 150 seconds (burn-in protection); silent |
| `haxxrain-calm` | Default. NIRUX haxxrain calm: the same rain and chrome logo without the bands of text, the clock (HH:MM) under the logo, moving with it every 150 seconds; silent |
| `afkclock` | NIRUX afkclock (NIRULOCK's `afkclock` without the prompt): a big segment clock in dim phosphor (scanlines, faint unlit segments, a blinking colon), the time away under it (AFK 00:42) and the chrome NIRUX logo above; `[afkclock] style` is `vfd` (default), `amber`, `flip` (split-flap cards that turn on the minute) or `accent`, `afk = false` hides the time away; draws only what changes, moves a few pixels every ten minutes; silent |
| `ready` | NIRUX ready (NIRULOCK's `ready` without the prompt): an original 8-bit home computer start screen, a border in the theme's accent, the NIRUX logo in block graphics, `**** NIRUX BASIC V0.15 ****` and `READY.`; once a minute it types `LIST` (a small program) and `RUN`, which prints the time, the time away and the day's quote (from `quotes`), then `READY.` and a blinking cursor, scrolling like the old machines; `[ready]` has `palette` (theme, classic, amber, green, mono), `border` (off, narrow, wide), `crt` (off, subtle, strong), `logo`, `afk`, `banner` and `real_figures`; draws only the changed text cells, pixel-identical to the lock above its prompt so the lock follows without a jump; silent |
| `shuffle` | One of the scenes in `shuffle` (default `clock`, `photos` and `dark`; `demo` and the others can be added), a new pick every time |

`photos` reads PNG and JPEG files two folder levels deep. When a picture
exists as `-4k` and `-8k` (the NIRUX wallpaper sets), the 4K one is used;
large JPEGs are decoded at a reduced size. Without any pictures the clock is
shown instead.

`dark-sid`, `ascii-sid` and `c64-sid` play exactly like NIRULOCK's pause music and share its player.
The music comes from the folder in NIRULOCK's `[pause_music]`, set in
`~/.config/niruui/lock.toml`. The default is `~/.local/share/nirux/music`,
where NIRUX installs its own eleven SID-style chiptunes (Ogg Vorbis), shown as
`♪ Ginnungagap  ·  NIRUX 1`. For your own SID collection set
`folder = "~/Music/SID"` there. The folder may hold `.sid` tunes (played by
`sidplayfp`, with the title, composer and year under the line) and `.ogg`,
`.oga`, `.opus`, `.flac` or `.wav` files (played by `pw-play`, `ffplay` or
`mpv`), mixed. An audio file whose tags name another artist than NIRUX shows
its title and artist. The tunes play shuffled, like NIRULOCK's (every tune
once before any repeats); `shuffle = false` under `[pause_music]` in
`lock.toml` plays them in natural order, here and in NIRULOCK. They play only if nothing else
played during the first 2 seconds. Choosing `dark-sid`, `ascii-sid` or `c64-sid` is the choice to play, so it also plays when
`niruidle` starts the saver; NIRULOCK's `enabled` and `on` do not apply. The
music stops when the display goes off, when a key or click ends the saver,
and when the lock takes over (`niruidle` ends the saver, and the player ends
with it). Without tunes or a player for them it stays silent.

`demo` puts a black window on each monitor inside the saver and starts
`nirudemo --into 0xWINDOW --loop --silent` for each one. NIRUDEMO draws the
demo into that window and follows its size; the saver keeps the keyboard
and pointer, so any key or click still ends it at once. NIRUDEMO runs in its
own process group with no input or output, dies with the saver, and is
stopped when the saver ends or the display goes off (and started again when
the display comes back). If `nirudemo` is not installed, or exits within
2 seconds of its start, that monitor shows `dark` instead (logged once).

![The c64 scene](docs/screenshots/c64.png)

`c64` draws a 320x200 C64 screen inside a border that reaches the edges of
each monitor, at the largest whole scale that leaves a border (4 on a 1080p
screen, 9 on 4K), with sharp pixels and centred to the pixel. It starts with
the blue BASIC screen, `LOAD"NIRUX",8,1` and loading stripes in the border,
then loops three parts of 24 seconds, the border closing over the screen
between them:

- NIRUX: raster bars in the border, a chunky NIRUX logo that bounces and
  stretches with a sheen running through it, and a DYCP scroller (each
  letter at its own height) with greetings and the time, mirrored in water.
- BIFROST: a rotating dot sphere with 24 shaded balls on a slowly changing
  Lissajous path in front of and behind it, the Elder Futhark runes for
  NIRUX above, and rainbow bars in the border.
- YGGDRASIL: the world tree, crown and roots, black before a dithered
  character plasma, with the time in the lower border.

Only the sixteen C64 colours are used: the theme's accent picks the logo's
ramp and its text colour the bars (a grey theme gives steel with the C64's
own blue). Each frame is drawn in C64 pixels, only the rows that changed are
sent (through MIT-SHM when the X server is local), and the X server scales
them with RENDER. It runs at 50 frames a second, slower on screens larger
than 2560x1440 in total, and about 2 % of one core at 1080p. With the display
off it draws nothing. `reduced_motion = true` shows a still picture of one
part, a new one every minute. Without RENDER, or at a colour depth other than
24 bits, it shows `dark` instead. The hostname is greeted only with
`show_hostname = true`.

With several monitors every scene draws on each one: the slide show scales
the picture for each screen, and the dark line glides on every screen on its
own path; `ascii` types the same text centred on every screen, sized for
each one. `reduced_motion = true` stops the drift and crossfade and moves
the dark line once a minute instead; `ascii` then shows the whole text at
once, with a still cursor, shifted a little every minute. `c64` draws the
same demo on every screen, each at its own scale.

### Clock layouts

| Layout | Composition |
|---|---|
| `cava` | Default. Large clock above the spectrum or a quote |
| `minimal` | Large centred clock |
| `terminal` | Left-aligned monospace screen with a `~$ idle` line |
| `runic` | The clock under a Hávamál stanza carved in runes (Nirufont Elderfuthark Carved), each line over its Latin text; `quote_runes = false` gives the clock with a discreet rune row |
| `corner` | Clock top-left, away time at the bottom |

The hostname is not shown unless you set `show_hostname = true`; it then
appears under the clock (`hostname:~$ idle` in `terminal`). The `haxxrain`
scenes never show it and ignore the key.

### Music or quotes

| `visual` | Shows |
|---|---|
| `auto` | Default. The CAVA spectrum only while music or radio plays, otherwise a quote |
| `cava` | The spectrum alone (CAVA runs whenever the display is on) |
| `quotes` | Quotes alone; CAVA never starts |
| `music` | The spectrum while music plays, otherwise nothing |
| `none` | Nothing; `visualizer = false` without `visual` also means `none` |

The quotes are plain text files in `~/.config/niru/quotes/`, shared with
NIRULOCK; see [docs/QUOTES.md](docs/QUOTES.md) for the format, how to add your
own and the sources of the built-in collections. How the spectrum, music
detection and power saving work is described in
[docs/BEHAVIOUR.md](docs/BEHAVIOUR.md).

## Configuration

Settings live in `~/.config/niruui/screensaver.toml` (XDG respected); see
[config.example.toml](config.example.toml). Colours follow the theme selected
in `~/.config/niruwm/config.toml`; `[palette]` overrides affect content only.

```toml
scene = "haxxrain-calm"         # haxxrain-calm (default), clock, photos, dark, dark-sid, ascii, ascii-sid, demo, c64, c64-sid, hifi, board, noir, haxxrain, afkclock, ready, shuffle
shuffle = ["clock", "photos", "dark"]
photos_folder = "~/Pictures/Wallpapers/NIRU"
photos_seconds = 20             # 5 to 3600
layout = "cava"                 # cava, minimal, terminal, runic, corner
visualizer = true
visual = "auto"                 # auto, music, cava, quotes, none
quotes = ["*"]                  # collections by name; * and ? patterns
show_media = true               # artist and title while music plays
font_size = 22.0
clock_size = 88.0
show_away_after_seconds = 60
dismiss_on_motion = false       # true: dismiss after 24 px of pointer motion
reduced_motion = false          # true: no fades
show_hostname = false           # true: show the machine name under the clock
battery_saver = false           # true: the still dark scene on battery
quote_runes = true              # runic layout: a Hávamál stanza in runes over its Latin text

follow_lock = false             # true: the lock's look when its layout has a scene (see under the block)

[afkclock]
style = "vfd"                   # vfd, amber, flip (split-flap cards) or accent
afk = true                      # false: no AFK 00:42 under the clock
```

**Following the lock's look.** With `follow_lock = true` the saver shows the scene that matches NIRULOCK's
layout in lock.toml, with the lock's own settings for it, so the saver and
the lock look the same and the step from one to the other is quiet:
`ascii-cava` and `ascii` give `ascii`, `demo` gives `c64`, and `hifi`,
`board`, `noir`, `haxxrain`, `haxxrain-calm` and `afkclock` give the scene
of the same name (`[afkclock]` is read from lock.toml). Any other lock
layout leaves `scene` as it is. Off by default.

**Fonts.** The text is Nirufont Mono when it is installed, else JetBrains
Mono or DejaVu Sans Mono; the `cava` layout's quotes are Nirufont Sans. A
`font_path` you set wins. The `runic` layout's stanzas are the `havamal-*`
collections and `~/.config/niru/quotes.txt`, a new one every five minutes;
the transliteration to the Elder Futhark is NIRULOCK's and is documented in
its README (Swedish and Old Norse letters included, a doubled letter carved
once, words separated by ᛫).

**Timing** (when the screensaver appears, when the lock follows, when the
display sleeps) belongs to `niruidle` and is set in the shared `[idle]`
section of `~/.config/niruwm/config.toml`, or with
`niructl timing set KEY MINUTES`. The older `idle_minutes`,
`lock_after_minutes` and `dpms_off_minutes` keys in `screensaver.toml` are
only used when the shared file sets no `[idle]` values.

On a HiDPI screen the text and clock sizes grow with the suite's scale: `NIRU_UI_SCALE`
(0.75 to 2.5, `1` turns it off), else `ui_scale` at the top of
`~/.config/niruwm/appearance.toml` (a number, or `"auto"` for the monitor's
physical size), else `Xft.dpi` / 96.

## Files and paths

| Path | Purpose |
|---|---|
| `~/.config/niruui/screensaver.toml` | Screensaver settings |
| `~/.config/niru/quotes/*.txt` | Quote collections (shared with NIRULOCK) |
| `~/.config/niruwm/config.toml` | Theme and the `[idle]` timing |
| `~/.local/bin/niruscreensaver` | Program |

## Troubleshooting

- **It never appears.** Check `niructl timing show` and that `niruidle` runs;
  idle inhibition (`Super+Shift+C`) also stops it.
- **The desktop shows through.** Make sure the compositor honours
  `_NET_WM_WINDOW_OPACITY`; the window class is `NIRUSCREENSAVER`.
- **No spectrum.** CAVA is not installed, `visual` is `quotes` or `none`, or
  (with `auto`) nothing is playing loud enough.
- **No music with `dark-sid`, `ascii-sid` or `c64-sid`.** The folder (NIRULOCK's
  `[pause_music] folder`, default `~/.local/share/nirux/music`, installed by
  NIRUX) must hold tunes, and their player must be installed (`pw-play`,
  `ffplay` or `mpv` for audio files, `sidplayfp` for `.sid`); the saver says
  why on standard error. Other audio playing as the saver starts keeps it
  silent.
- **`c64` shows the dark line.** The X server has no RENDER extension or
  is not at 24-bit colour; the saver says so on standard error.
- **`demo` shows the dark line.** `nirudemo` is not on `PATH` or exited at
  once; the saver says so on standard error.
- **`photos` shows the clock.** `photos_folder` has no PNG or JPEG pictures;
  the saver says so on standard error.
- **The saver exits at once.** The keyboard or pointer grab failed (another
  program holds it); it exits non-zero rather than pretend.
- **Display power debugging.** `NIRUSCREENSAVER_TRACE=1` logs how the display
  power state is followed.

## Uninstall

With NIRUX, use `nirux uninstall`. A standalone install is removed with:

```sh
./install.sh --uninstall
```

## Building from source

```sh
cargo build --release --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
sh tests/resource-check.sh target/release/niruscreensaver   # Xvfb, xdotool, xev
sh tests/installer.sh
```

The code shared with NIRULOCK (CAVA, the audio detector, the quote panel and
collections, the palette, the text renderer, the pause-music player used by
`dark-sid` and the 8x8 pixel font) comes from NIRUKIT (`nirukit::retro`,
feature `retro`, and `nirukit::pixfont`), pinned by tag in `Cargo.toml`;
a fix there reaches both programs.
`NIRU_CAVA_TRACE=/path/to/file` appends one line per spectrum frame (the
milliseconds since start, `L`ive, `S`ilent or display `O`ff, the sequence
number of the CAVA or NIRUAUVI frame shown, how many milliseconds ago it
arrived, and the 48 bar heights) for measuring motion and frame pacing: with
CAVA a repeated or jumping sequence number is a repeated or skipped frame.
The first line, `# monotonic_ns N`, is the CLOCK_MONOTONIC time of the
trace's zero, to line the trace up with a test signal. It records nothing
else. Measure the motion, not only the pacing: the mean second difference of
the bar heights from frame to frame (jerk) showed what even frame intervals
and a low latency did not.

## Status, disclaimer and how it's made

**Status: beta.** NIRUSCREENSAVER runs on all my machines; I keep tuning the
spectrum's smoothness and power use.

NIRUX and every niru* project are made by me, Nicklas Rudolfsson
([@nirucon](https://github.com/nirucon)), for me. They are tailored to my own
needs, preferences and workflows, on my own machines. If they fit yours too,
that's a nice bonus.

- **Free and open source.** Anyone is free to use, study, change and share
  it under the [MIT License](LICENSE).
- **No guarantees.** There is no warranty of any kind. Use it at your own
  risk, read what you install and keep backups of anything that matters.
- **How it's made.** Some of these projects I built from scratch by hand. In
  more recent releases I have used Claude, Anthropic's AI, to do much of the
  heavy lifting under my direction: I decide what to build and how it should
  behave, and I test it on my own machines. It saves me a lot of time, and
  the result is quite OK.
- **Alpha, beta, dev, and maybe forever.** Most things here are alpha, beta
  or dev, and may stay that way. Maybe one day there will be a real stable
  release, but given how fast development moves, and how I am as a person,
  maybe never :)

| Label | Meaning |
|---|---|
| dev | Under active construction; may not build, install or work yet. |
| alpha | Works on my machines, but incomplete or rough; expect breaking changes. |
| beta | In daily use on my machines and mostly complete; rough edges remain. |

## License

MIT License, see [LICENSE](LICENSE). Copyright (c) 2026 Nicklas Rudolfsson.
