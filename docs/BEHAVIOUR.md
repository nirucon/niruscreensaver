# How NIRUSCREENSAVER behaves

Technical details behind the [README](../README.md): the CAVA spectrum,
music detection, the media line and power use.

## Dismissing and compositing

NIRUSCREENSAVER is not a lock. A key or click dismisses the screen. The
dismissing key or click is swallowed, release included, so it never types
into or clicks the window underneath. Pointer motion does not dismiss by
default, so a bumped desk does not wake the screen; `dismiss_on_motion = true`
dismisses once the pointer has moved more than 24 px since the screen
appeared. Root and output resizes keep full coverage. If the keyboard or
pointer grab fails, the saver exits non-zero instead of claiming success. Use
[NIRULOCK](https://github.com/nirucon/nirulock) for locking.

The window asks compositors for full opacity (`_NET_WM_WINDOW_OPACITY`) and
has the class `NIRUSCREENSAVER`, so picom cannot dim it and show the desktop
through it. It fades in from black over 300 ms; `reduced_motion = true` shows
it at once.

## The CAVA spectrum

The `cava` layout samples system audio through [CAVA](https://github.com/karlstav/cava)
at 30 frames per second and uses the same fast-attack, slower-release smoothing
as NIRUAMP. Each CAVA frame is painted the moment it arrives, so every frame is
shown exactly once. Only the spectrum rectangle is repainted between full clock frames,
and CopyArea exposures are disabled. Bars are drawn from the active NIRUX
theme's focus colour, with a lighter peak, so the spectrum follows every suite
theme. Set `visualizer = false` to keep the cava composition without the
spectrum. If CAVA is not installed, the clock (and the hostname, with `show_hostname = true`) is still shown;
install `cava` to enable the bars. With the default `visual = "auto"` CAVA
only runs while music plays.

With NIRUAUVI (`spectrum_source = "auto"` and `niruauvi` installed, or
`"niruauvi"`) the spectrum is painted on an even 60 fps clock of its own
while music plays, not when a frame arrives. NIRUAUVI's frames carry the
capture time of their newest sample, and the bars are placed on that audio
time line: the sound server hands over audio in blocks that do not match
the frame rate (with a 512-sample quantum every fourth frame has no new
audio and the next one twice as much), so a picture per arrival moved
unevenly. The heights are interpolated between the frames around the shown
moment, a few milliseconds behind the newest sound, then smoothed by
`spectrum_smoothing`: a light blur with the neighbouring bars, an adaptive
settle that passes a beat at once but lets the small flicker of the
analysis drift over a few hundred milliseconds, a 12 ms attack and a
gravity fall that speeds up the longer a bar falls. `calm` (the default)
moves less than CAVA did frame to frame and shows a beat about 40 ms after
it sounds (CAVA about 90 ms); `balanced` keeps more of the music's detail
and `direct` shows the analysis almost as it is (about 27 ms). The colour
tiers blend into each other, so a bar at a tier's edge no longer flickers
between two colours. When nothing moves and no new frame has come, the clock
stops and only new sound wakes the screensaver, so silence costs no
repaints.

## Music detection (`visual = "auto"`)

With `auto`, a small PulseAudio client (PipeWire serves the same API through
`pipewire-pulse`; libpulse is loaded at run time, so it is not a build or run
dependency) watches the playback streams through subscription events. Only
while a stream is playing (not corked) does it open a peak monitor on the
default sink's monitor, at ten peaks a second delivered five times a second;
with no stream nothing is polled at all. CAVA is started when the peak has
stayed above about -54 dBFS for 300 ms, so an always-present but silent stream
(an idle MIDI synthesizer) never starts it, and it is stopped and reaped, not
just paused, after 5 s of silence. The change fades the quote out and the
spectrum in; the bars still rise from flat with the usual attack. Without a
sound server the panel shows quotes and the client retries in the background
(every 2 s, backing off to once a minute). With the display off nothing runs:
no CAVA, no peak monitor, no quote changes. `reduced_motion = true` changes
quotes and the spectrum without fades.

A quote changes to another, chosen at random, every minute with a soft fade;
between changes nothing is redrawn. It is drawn in the NIRUX theme font and
colours, centred where the spectrum would be, wrapped to about 64 characters,
with a smaller size (down to half, at least 11 px) when it is long and an
ellipsis when it still does not fit. Attributions are muted.

The quote collections themselves are described in [QUOTES.md](QUOTES.md).

## Media line

While audio plays, `show_media = true` (the default) shows the playing MPRIS
track as "Artist – Title" under the spectrum. It needs `playerctl`, which is
started once with `--follow` while the spectrum is live and reports each track
change, so nothing is polled.

## Power

The spectrum only runs while it can be seen and has something to show:

- **Display off** (DPMS not `On`, for example after `dpms_off_minutes`): CAVA
  and `playerctl` are stopped and reaped and one static frame stays. They
  restart within a second of the display coming back. DPMS 1.2 servers report
  the change as an event; older ones are checked every 2 s and at once on
  input.
- **Silence**: after 2 s with every bar below the noise floor the
  per-frame repaint stops after one flat frame, `playerctl` is stopped, and the first
  non-silent sample resumes it. CAVA's own `sleep_timer` pauses its output
  during the same silence. When sound returns the bars rise from the flat
  frame with the normal attack instead of jumping to the first sample, and
  quiet sounds just above the noise floor grow from zero.
- With nothing to animate the saver wakes only for the minute clock and the
  away text. CAVA runs with a fixed sensitivity and the levels are normalized
  in the saver, so the noise of an idle audio stream never looks like sound.
  CAVA dies with the saver (`PDEATHSIG`), and its temporary config is removed
  after the first frame.

## The demo scene

`demo` creates one black child window per monitor inside the saver's window
and starts `nirudemo --into 0xWINDOW --loop --silent` for each, once the
window exists on the server. The window has no event mask: every key, click
and motion goes to the saver, which holds the keyboard and pointer grabs, so
dismissing works exactly as in the other scenes and NIRUDEMO never sees input.
NIRUDEMO draws over its own X connection and follows the window's size; the
saver moves and resizes the windows when the monitors change and starts over
when their number changes.

Each NIRUDEMO runs in its own session and process group, with stdin, stdout
and stderr on `/dev/null`, and `PR_SET_PDEATHSIG` set to `SIGKILL`, so it
dies with the saver even if the saver is killed. When the saver ends or the
display goes off its group gets `SIGTERM`, then `SIGKILL` after 0.5 s, and it
is reaped; it starts again when the display comes back. Without `nirudemo` on
`PATH`, or when one exits within 2 s of its start, that monitor shows the
`dark` scene instead (one log line); one that ends later is started again.
While the demos run the saver looks at them every 2 s (every 0.2 s in their
first 2 s) and draws nothing itself. The scene plays no music.

## The c64 scene

`c64` keeps one frame buffer per monitor in C64 pixels, one byte a pixel
(about 480x270 for a 1080p monitor, whatever its size), drawn from the time
alone. Each frame is compared with the one before; only the bands of rows
that changed are turned into pixels through a 16 colour table, written to a
System V shared memory segment (MIT-SHM; a plain PutImage in bands where the
server cannot map it, as over ssh) and put into a pixmap of the same size.
The server then scales those bands onto the window with RENDER, nearest
neighbour, at a whole scale. The segment is marked for removal as soon as
the server has attached it, so it never outlives the saver.

Motion advances in whole frames: 50 a second up to 2560x1440 monitor pixels
in total, then slower, at most 25 a second. Every tenth frame waits for a
round trip, so a busy server is never flooded. With the display off no
frame is drawn and the loop sleeps; `c64-sid` also stops its music then
(when NIRULOCK's `stop_on_display_off` says so) and the CAVA child it
starts with the player to follow the beat (only when there are tunes to
play; CAVA pauses itself in silence as in the clock scene). Measured in Xvfb at 1920x1080
over a whole loop: about 1.8 % of one core for the saver (2 % in the busiest
part), 5 % for the X server's scaling (software in Xvfb, a GPU does it on
real hardware), 55 wakeups a second and 5.5 MB resident.

## The hifi, board and noir scenes

They are NIRULOCK's layouts of the same names, drawn by
`nirukit::retro::{hifi, board, noir}` (see NIRULOCK's BEHAVIOUR.md for the
meter ballistics, the flaps and the film); `src/scenes/vintage.rs` places
them on each screen with the clock (hifi, noir) or the board's own clock
row. The rack and the board draw at 60 fps only while something moves and
otherwise sleep until the minute changes or a helper wakes them (audio
detector, NIRUAUVI's first sound, quotes, calendar, media follower); the
film runs at 24 fps. Each frame's changed rectangles reach the back buffer
through MIT-SHM (`nirukit::retro::paint::Upload`, one per screen, two
segments the picture's size taking turns), so no image bytes go through the
X socket; without MIT-SHM (a remote display, `NIRU_NO_SHM`) they go out
with PutImage as before 0.30, the same pixels. The scenes are always
silent: no flap sound, no rain.
The board shows NOW PLAYING and NEXT (no away time) and takes its privacy
from NIRULOCK's `[board] show_details` in `lock.toml` (default `false`:
generic words and times only). With the display off nothing is drawn;
`[motion] reduced` and the battery saver show still scenes.

## The haxxrain scenes

NIRULOCK's `haxxrain` layout without the prompt, drawn by
`nirukit::retro::haxxrain` with `Role::Saver` (see NIRULOCK's BEHAVIOUR.md);
`src/scenes/haxxrain.rs` makes one scene per screen. 15 frames a second on
an even clock while the display is on, only the cells that changed, copied
to the window together with one flush. The logo dissolves into the rain
and forms again at another place every 150 seconds; decoded bands avoid
the logo where it is and where it goes next. With `reduced_motion` (and the
battery saver) the rain is still and the logo jumps once a minute. The
texts are NIRUX, A MINIMAL X11 DESKTOP, the clock (HH:MM) and the time
away (AFK 17 MIN, AFK 1 H 05 MIN), counted from the last real input
(`NIRU_LAST_INPUT` from NIRUIDLE, else the X idle time when the screensaver
started), so it reads at least the idle timeout. The host name is never
shown; this scene ignores `show_hostname`. Silent.

Each frame is drawn one frame ahead, for its own deadline, onto the back
buffer; at the deadline only its copy to the window is left, sent and
flushed at once, then the next frame is drawn. The changed cells reach the
back buffer through MIT-SHM, two segments the screen's size taking turns
(`nirukit::retro::paint::Upload`). Without MIT-SHM (a remote display,
`NIRU_NO_SHM`) PutImage is the fallback and each frame is drawn at its
deadline as before 0.29: the same pixels either way. So
a slow CPU (a laptop in its power saver) keeps the even 15 frames a second.

`haxxrain-calm` (`Scene::new_calm`): the same without the decoded bands,
and the clock (HH:MM) under the logo in the retro font, centred on its
letters, forming, dissolving and moving with it (the logo and the clock are
placed as one block).

## Shared code

The CAVA, audio detector, panel, quotes, palette, text renderer and
pause-music code, the built-in quote collections and the 8x8 pixel font are
shared with NIRULOCK through NIRUKIT (`nirukit::retro`, feature `retro`, and
`nirukit::pixfont`), pinned by tag in `Cargo.toml`.

A missing runic font omits the ornament and never draws empty glyph boxes.

