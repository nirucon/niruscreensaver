#!/bin/sh
# Repeated exposures must not reload fonts; input still dismisses immediately.
# Its own process group: whatever it starts ends with it (tests/pgroup.sh).
# shellcheck disable=SC1091
. "$(dirname "$0")/pgroup.sh"
set -eu
BIN=${1:?path to niruscreensaver}
MODE=${2:-check}
# The private Xvfb's display number (default 95).
N=${3:-${XVFB_DISPLAY:-95}}
TEST=$(mktemp -d)
SAVER=; XVFB=; XEV=
cleanup() {
  if [ -n "$SAVER" ]; then kill "$SAVER" 2>/dev/null || :; wait "$SAVER" 2>/dev/null || :; fi
  if [ -n "$XEV" ]; then kill "$XEV" 2>/dev/null || :; fi
  if [ -n "$XVFB" ]; then kill "$XVFB" 2>/dev/null || :; wait "$XVFB" 2>/dev/null || :; fi
  rm -rf "$TEST"
}
trap cleanup EXIT INT TERM
wait_gone() {
  i=0
  while kill -0 "$SAVER" 2>/dev/null; do
    state=$(ps -o stat= -p "$SAVER" 2>/dev/null || true)
    case "$state" in ''|Z*) break ;; esac
    i=$((i+1)); [ "$i" -lt 40 ] || { echo "FAIL saver did not exit"; exit 1; }; sleep 0.05
  done
  wait "$SAVER"
  SAVER=
}
mkdir -p "$TEST/bin"
TEST_FONT=$(fc-match -f '%{file}' monospace)
export TEST_FONT
export FONT_LOG=$TEST/font-probes DISPLAY=:$N XDG_CONFIG_HOME=$TEST/config
cat > "$TEST/bin/fc-match" <<'HELPER'
#!/bin/sh
printf 'font\n' >> "$FONT_LOG"
printf '%s' "$TEST_FONT"
HELPER
chmod +x "$TEST/bin/fc-match"
export PATH=$TEST/bin:$PATH
# The fixture CAVA is the spectrum here: never an installed NIRUAUVI
# (spectrum_source auto would prefer it, and it hears no sound).
export NIRUAUVI_BIN="$TEST/no-niruauvi"
# Waits are for a condition, polled every 25 ms with a timeout, not fixed:
# wait_for CONDITION... (5 s), or wait_for_in SECONDS CONDITION...
wait_for_in() {
  limit=$(($1 * 40)); shift
  i=0
  until "$@"; do
    i=$((i + 1)); [ "$i" -lt "$limit" ] || return 1
    sleep 0.025
  done
}
wait_for() { wait_for_in 5 "$@"; }
# The saver is up: its window has the input focus, which it sets after
# taking the keyboard and the pointer.
focused() {
  [ -n "$SAVER" ] && kill -0 "$SAVER" 2>/dev/null || return 1
  [ "$(xdotool getwindowname "$(xdotool getwindowfocus 2>/dev/null)" 2>/dev/null)" = NIRUSCREENSAVER ]
}
ready() { wait_for focused || { cat "$1" 2>/dev/null; echo "FAIL saver not ready"; exit 1; }; }
Xvfb ":$N" -screen 0 1024x768x24 -nolisten tcp -noreset > "$TEST/xvfb.log" 2>&1 & XVFB=$!
wait_for xdpyinfo -display ":$N" > /dev/null 2>&1 || { cat "$TEST/xvfb.log"; echo "FAIL Xvfb :$N did not start"; exit 1; }
"$BIN" > "$TEST/saver.log" 2>&1 & SAVER=$!
ready "$TEST/saver.log"
# Start-up looks up the text and the rune font once each; exposures add none.
# They follow the grabs at once; wait for both (or a second, as before, when
# there is no rune font).
font_lookups() { [ "$(wc -l < "$FONT_LOG" 2>/dev/null || echo 0)" -ge 2 ]; }
wait_for_in 1 font_lookups || :
startup=$(wc -l < "$FONT_LOG")
for _ in 1 2 3 4 5; do xrefresh; sleep 0.2; done
# Until the saver has handled them: its drawing thread is idle for 150 ms
# (at most 2 s; it used to be a fixed second).
main_switches() { awk '/ctxt_switches/{s+=$2} END{print s+0}' /proc/"$SAVER"/task/"$SAVER"/status; }
idle() { a=$(main_switches); sleep 0.15; [ "$(main_switches)" = "$a" ]; }
wait_for_in 2 idle || :
kill -0 "$SAVER"
probes=$(($(wc -l < "$FONT_LOG") - startup))
rss=$(awk '/VmRSS:/{print $2}' "/proc/$SAVER/status")
printf 'five exposures: startup_font_lookups=%s font_discoveries=%s RSS_KiB=%s\n' "$startup" "$probes" "$rss"
if [ "$MODE" != baseline ]; then [ "$probes" -eq 0 ] && [ "$startup" -le 2 ]; fi
xdotool key space
i=0
while kill -0 "$SAVER" 2>/dev/null; do
  state=$(ps -o stat= -p "$SAVER" 2>/dev/null || true)
  case "$state" in ''|Z*) break ;; esac
  i=$((i+1)); [ "$i" -lt 40 ]; sleep 0.05
done
wait "$SAVER"
SAVER=

# A mouse click is an equally explicit dismissal.
"$BIN" > "$TEST/saver-click.log" 2>&1 & SAVER=$!
ready "$TEST/saver-click.log"
xdotool click 1
i=0
while kill -0 "$SAVER" 2>/dev/null; do
  state=$(ps -o stat= -p "$SAVER" 2>/dev/null || true)
  case "$state" in ''|Z*) break ;; esac
  i=$((i+1)); [ "$i" -lt 40 ]; sleep 0.05
done
wait "$SAVER"
SAVER=

# A root resize must resize the covering window and its backing pixmap.
geometry() {
  wid=$(xwininfo -root -tree | awk '/"NIRUSCREENSAVER"/{print $1; exit}')
  [ -n "$wid" ] || return 1
  xwininfo -id "$wid" | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w "x" h}'
}
"$BIN" > "$TEST/saver-resize.log" 2>&1 & SAVER=$!
ready "$TEST/saver-resize.log"
[ "$(geometry)" = 1024x768 ] || { echo "FAIL initial geometry: $(geometry)"; exit 1; }
# A compositor must not dim the saver: full opacity and a stable class (S2).
wid=$(xwininfo -root -tree | awk '/"NIRUSCREENSAVER"/{print $1; exit}')
xprop -id "$wid" _NET_WM_WINDOW_OPACITY WM_CLASS > "$TEST/props"
grep -qx '_NET_WM_WINDOW_OPACITY(CARDINAL) = 4294967295' "$TEST/props" || { cat "$TEST/props"; echo "FAIL opacity hint"; exit 1; }
grep -qx 'WM_CLASS(STRING) = "NIRUSCREENSAVER", "NIRUSCREENSAVER"' "$TEST/props" || { cat "$TEST/props"; echo "FAIL WM_CLASS"; exit 1; }
is_geometry() { [ "$(geometry)" = "$1" ]; }
xrandr --fb 800x600 >/dev/null 2>&1 || true
wait_for is_geometry 800x600 || :
[ "$(geometry)" = 800x600 ] || { echo "FAIL shrink geometry: $(geometry)"; exit 1; }
xrandr --fb 1024x768 >/dev/null 2>&1 || true
wait_for is_geometry 1024x768 || :
[ "$(geometry)" = 1024x768 ] || { echo "FAIL restore geometry: $(geometry)"; exit 1; }
xdotool key space
i=0
while kill -0 "$SAVER" 2>/dev/null; do
  state=$(ps -o stat= -p "$SAVER" 2>/dev/null || true)
  case "$state" in ''|Z*) break ;; esac
  i=$((i+1)); [ "$i" -lt 40 ]; sleep 0.05
done
wait "$SAVER"
SAVER=

# The dismissing key or click never reaches the focused application, neither
# its press nor its release (S3). xev stands in for a terminal under the pointer.
xev -event keyboard -event button -geometry 400x300+0+0 > "$TEST/xev.log" 2>&1 & XEV=$!
xev_up() { xdotool search --name '^Event Tester$' > /dev/null 2>&1; }
wait_for xev_up || { echo "FAIL xev did not open"; exit 1; }
xdotool mousemove 100 100
xdotool windowfocus --sync "$(xdotool search --name '^Event Tester$' | head -1)"
for input in key button; do
  "$BIN" > "$TEST/saver-$input.log" 2>&1 & SAVER=$!
  ready "$TEST/saver-$input.log"
  if [ "$input" = key ]; then xdotool keydown a; else xdotool mousedown 1; fi
  sleep 0.3
  kill -0 "$SAVER" || { echo "FAIL saver ungrabbed with the $input still down"; exit 1; }
  if [ "$input" = key ]; then xdotool keyup a; else xdotool mouseup 1; fi
  wait_gone
done
xdotool key b
sleep 0.5
kill "$XEV" 2>/dev/null || :; wait "$XEV" 2>/dev/null || :
grep -q 'keysym 0x62, b' "$TEST/xev.log" || { echo "FAIL xev saw no control key"; exit 1; }
if grep -q 'keysym 0x61, a' "$TEST/xev.log" || grep -q '^Button' "$TEST/xev.log"; then
  grep -E '^(Key|Button)' -A2 "$TEST/xev.log"; echo "FAIL dismissing input leaked to the focused window"; exit 1
fi

# Pointer motion dismisses only with dismiss_on_motion, beyond 24 px (S4).
# Moves are relative to where the pointer is: Xvfb may refuse to warp it.
pointer_to() {
  eval "$(xdotool getmouselocation --shell)"
  xdotool mousemove $((X + $1)) $((Y + $2))
}
"$BIN" > "$TEST/saver-motion.log" 2>&1 & SAVER=$!
ready "$TEST/saver-motion.log"
pointer_to 200 150; sleep 0.5
kill -0 "$SAVER" || { echo "FAIL motion dismissed by default"; exit 1; }
xdotool key space; wait_gone
mkdir -p "$XDG_CONFIG_HOME/niruui"
printf 'dismiss_on_motion = true\n' > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
"$BIN" > "$TEST/saver-motion.log" 2>&1 & SAVER=$!
ready "$TEST/saver-motion.log"
pointer_to 10 10; sleep 0.5
kill -0 "$SAVER" || { echo "FAIL a 14 px move dismissed"; exit 1; }
pointer_to 40 0; sleep 0.2
wait_gone
rm "$XDG_CONFIG_HOME/niruui/screensaver.toml"

# CAVA pauses for silence and resumes on sound (S1); the media line follows
# only while the spectrum is live (U1). The fixture CAVA plays 3 s of bars,
# 2 s of zeros, then writes nothing, as CAVA's sleep_timer does, until told
# to resume. Wakeups are counted over every thread of the saver.
i=0; : > "$TEST/loud.bin"; : > "$TEST/zero.bin"
while [ "$i" -lt 48 ]; do printf '\320\007' >> "$TEST/loud.bin"; printf '\000\000' >> "$TEST/zero.bin"; i=$((i+1)); done
mkfifo "$TEST/never"
export FIXTURE=$TEST
cat > "$TEST/bin/cava" <<'HELPER'
#!/bin/sh
frames() { i=0; while [ "$i" -lt "$2" ]; do cat "$FIXTURE/$1.bin"; sleep 0.033; i=$((i+1)); done; }
frames loud 90
frames zero 60
while [ ! -e "$FIXTURE/resume" ]; do sleep 0.2; done
frames loud 100000
HELPER
cat > "$TEST/bin/playerctl" <<'HELPER'
#!/bin/sh
printf 'Playing\tFixture Artist\tFixture Title\n'
read -r _ < "$FIXTURE/never"
HELPER
chmod +x "$TEST/bin/cava" "$TEST/bin/playerctl"
wakeups() { cat /proc/"$SAVER"/task/*/status | awk '/ctxt_switches/{s+=$2} END{print s+0}'; }
ticks() { awk '{print $14+$15}' /proc/"$SAVER"/stat; }
children() { pgrep -c -P "$SAVER" -x "$1" || :; }
# The spectrum alone, as before 0.11: CAVA runs whenever the display is on.
mkdir -p "$XDG_CONFIG_HOME/niruui"
printf 'scene = "clock"\nvisual = "cava"\n' > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
TMPDIR=$TEST NIRUSCREENSAVER_TRACE=1 "$BIN" > "$TEST/saver-cava.log" 2>&1 & SAVER=$!
sleep 1.5
[ "$(children cava)" -eq 1 ] || { echo "FAIL fixture cava not running"; exit 1; }
[ "$(children playerctl)" -eq 1 ] || { echo "FAIL media follower not running while live"; exit 1; }
ls "$TEST"/niru-cava-*.conf > /dev/null 2>&1 && { echo "FAIL cava config left after the first frame"; exit 1; }
w0=$(wakeups); t0=$(ticks); sleep 1; live=$(($(wakeups) - w0)); live_ticks=$(($(ticks) - t0))
# Silence starts at 3 s; the repaint must have stopped by 6 s.
sleep 4.5
w0=$(wakeups); t0=$(ticks); sleep 3; quiet=$(($(wakeups) - w0)); quiet_ticks=$(($(ticks) - t0))
[ "$(children playerctl)" -eq 0 ] || { echo "FAIL media follower kept running in silence"; exit 1; }
[ "$(children cava)" -eq 1 ] || { echo "FAIL cava should stay up in silence"; exit 1; }
touch "$TEST/resume"
sleep 1.5
w0=$(wakeups); sleep 1; resumed=$(($(wakeups) - w0))
printf 'cava fixture: live=%s/s (%s ticks) silent=%s/3s (%s ticks) resumed=%s/s\n' "$live" "$live_ticks" "$quiet" "$quiet_ticks" "$resumed"
[ "$live" -ge 30 ] || { echo "FAIL no 30 fps repaint while live"; exit 1; }
[ "$quiet" -le 6 ] || { echo "FAIL more than 2 wakeups/s in silence"; exit 1; }
[ "$quiet_ticks" -le 1 ] || { echo "FAIL CPU used in silence"; exit 1; }
[ "$resumed" -ge 30 ] || { echo "FAIL spectrum did not resume on sound"; exit 1; }
[ "$(children playerctl)" -eq 1 ] || { echo "FAIL media follower not back with sound"; exit 1; }
xdotool key space; wait_gone
pgrep -f "$TEST/bin/cava" > /dev/null && { echo "FAIL cava outlived the saver"; exit 1; }
pgrep -f "$TEST/bin/playerctl" > /dev/null && { echo "FAIL playerctl outlived the saver"; exit 1; }
rm "$XDG_CONFIG_HOME/niruui/screensaver.toml"

# The clock scene with visual = "auto" (the default) without a sound server:
# quotes, never CAVA, even though the fixture would play, and a static
# screen between changes.
touch "$TEST/resume"
printf 'scene = "clock"\n' > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
PULSE_SERVER=unix:$TEST/no-server "$BIN" > "$TEST/saver-auto.log" 2>&1 & SAVER=$!
sleep 3
kill -0 "$SAVER" || { cat "$TEST/saver-auto.log"; exit 1; }
quotes=$XDG_CONFIG_HOME/niru/quotes
for name in havamal-en havamal-sv stoic-en stoic-sv; do
  [ -f "$quotes/$name.txt" ] || { echo "FAIL the collection $name was not written"; exit 1; }
  [ "$(stat -c %a "$quotes/$name.txt")" = 644 ] || { echo "FAIL $name.txt is not 0644"; exit 1; }
done
[ "$(children cava)" -eq 0 ] || { echo "FAIL CAVA started without music"; exit 1; }
# The drawing thread must sleep between quote changes. The audio detector's
# own thread retries the missing sound server with a back-off (2 s, 4 s, ...
# up to a minute), so it is bounded separately.
main_wakeups() { awk '/ctxt_switches/{s+=$2} END{print s+0}' /proc/"$SAVER"/task/"$SAVER"/status; }
w0=$(wakeups); m0=$(main_wakeups); t0=$(ticks); sleep 3
quiet=$(($(wakeups) - w0)); main=$(($(main_wakeups) - m0)); quiet_ticks=$(($(ticks) - t0))
printf 'quotes: %s wakeups/3s on the drawing thread, %s in all threads (%s ticks), no CAVA\n' "$main" "$quiet" "$quiet_ticks"
[ "$main" -le 2 ] || { echo "FAIL the quote view woke between changes"; exit 1; }
[ "$quiet" -le 30 ] || { echo "FAIL the audio detector retried too often"; exit 1; }
[ "$quiet_ticks" -le 1 ] || { echo "FAIL CPU used on the quote view"; exit 1; }
printf 'My own quote\n' > "$quotes/havamal-en.txt"
rm "$quotes/stoic-sv.txt"
xdotool key space; wait_gone
PULSE_SERVER=unix:$TEST/no-server "$BIN" > "$TEST/saver-auto.log" 2>&1 & SAVER=$!
sleep 2
[ "$(cat "$quotes/havamal-en.txt")" = "My own quote" ] || { echo "FAIL a collection was overwritten"; exit 1; }
[ ! -e "$quotes/stoic-sv.txt" ] || { echo "FAIL a deleted collection was recreated"; exit 1; }
xdotool key space; wait_gone
rm "$TEST/bin/cava" "$TEST/bin/playerctl" "$XDG_CONFIG_HOME/niruui/screensaver.toml"

# demo: a fake nirudemo records its arguments and whether the window it was
# given exists, then waits to be stopped. The saver keeps the input, and the
# demo dies with it.
printf 'scene = "demo"\n' > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
cat > "$TEST/bin/nirudemo" <<'HELPER'
#!/bin/sh
wid=$2
xwininfo -id "$wid" > "$FIXTURE/demo-window" 2>&1 || echo missing >> "$FIXTURE/demo-window"
printf '%s ' "$$" "$@" > "$FIXTURE/demo-args.tmp"
mv "$FIXTURE/demo-args.tmp" "$FIXTURE/demo-args"
exec sleep 300
HELPER
chmod +x "$TEST/bin/nirudemo"
"$BIN" > "$TEST/saver-demo.log" 2>&1 & SAVER=$!
i=0
while [ ! -s "$TEST/demo-args" ] && [ "$i" -lt 60 ]; do sleep 0.05; i=$((i+1)); done
[ -s "$TEST/demo-args" ] || { cat "$TEST/saver-demo.log"; echo "FAIL demo did not start nirudemo"; exit 1; }
read -r demo_pid demo_into demo_wid demo_rest < "$TEST/demo-args" || :
[ "$demo_into $demo_rest" = "--into --loop --silent " ] || [ "$demo_into $demo_rest" = "--into --loop --silent" ] ||
  { cat "$TEST/demo-args"; echo "FAIL nirudemo command line"; exit 1; }
case "$demo_wid" in 0x[0-9a-f]*) ;; *) echo "FAIL window id $demo_wid"; exit 1 ;; esac
grep -q missing "$TEST/demo-window" && { cat "$TEST/demo-window"; echo "FAIL the demo window did not exist"; exit 1; }
grep -q 'Width: 1024' "$TEST/demo-window" || { cat "$TEST/demo-window"; echo "FAIL the demo window does not cover the monitor"; exit 1; }
sleep 2.5
kill -0 "$demo_pid" || { cat "$TEST/saver-demo.log"; echo "FAIL nirudemo did not keep running"; exit 1; }
[ "$(ps -o pgid= -p "$demo_pid" | tr -d ' ')" = "$demo_pid" ] || { echo "FAIL nirudemo is not in its own process group"; exit 1; }
grep -q 'dark scene' "$TEST/saver-demo.log" && { cat "$TEST/saver-demo.log"; echo "FAIL demo fell back with a running nirudemo"; exit 1; }
xdotool key space; wait_gone
i=0
while kill -0 "$demo_pid" 2>/dev/null && [ "$i" -lt 20 ]; do sleep 0.05; i=$((i+1)); done
kill -0 "$demo_pid" 2>/dev/null && { echo "FAIL nirudemo outlived the saver"; exit 1; }
# Frugal mode (on battery, _NIRUX_FRUGAL = "1" on the root): the chosen scene
# still runs by default; only battery_saver = true shows the dark scene.
xprop -root -f _NIRUX_FRUGAL 8s -set _NIRUX_FRUGAL 1
rm -f "$TEST/demo-args"
"$BIN" > "$TEST/saver-frugal.log" 2>&1 & SAVER=$!
demo_started() { [ -s "$TEST/demo-args" ]; }
wait_for demo_started || { cat "$TEST/saver-frugal.log"; echo "FAIL on battery the chosen scene did not run"; exit 1; }
xdotool key space; wait_gone
printf 'scene = "demo"\nbattery_saver = true\n' > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
rm -f "$TEST/demo-args"
"$BIN" > "$TEST/saver-frugal-saver.log" 2>&1 & SAVER=$!
ready "$TEST/saver-frugal-saver.log"
sleep 1
[ ! -e "$TEST/demo-args" ] || { echo "FAIL battery_saver = true still ran the demo on battery"; exit 1; }
xdotool key space; wait_gone
xprop -root -remove _NIRUX_FRUGAL
printf 'scene = "demo"\n' > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
printf 'PASS: on battery the chosen scene runs; battery_saver = true shows the dark scene\n'
# A nirudemo that exits at once: dark on that monitor, logged once, and the
# saver still runs until a key.
printf '#!/bin/sh\necho started >> "$FIXTURE/demo-quick"\nexit 1\n' > "$TEST/bin/nirudemo"
"$BIN" > "$TEST/saver-demo-quick.log" 2>&1 & SAVER=$!
sleep 2
kill -0 "$SAVER" || { cat "$TEST/saver-demo-quick.log"; echo "FAIL the saver ended when nirudemo failed"; exit 1; }
[ "$(wc -l < "$TEST/demo-quick")" -eq 1 ] || { echo "FAIL a failing nirudemo was started again"; exit 1; }
[ "$(grep -c 'exited within 2 s; showing the dark scene' "$TEST/saver-demo-quick.log")" -eq 1 ] ||
  { cat "$TEST/saver-demo-quick.log"; echo "FAIL the fallback was not logged once"; exit 1; }
wid=$(xwininfo -root -tree | awk '/"NIRUSCREENSAVER"/{print $1; exit}')
xwininfo -id "$wid" -children | grep -q '0 children' || { xwininfo -id "$wid" -children; echo "FAIL the demo window stayed"; exit 1; }
xdotool click 1; wait_gone
rm "$TEST/bin/nirudemo"
# No nirudemo at all.
if ! PATH=$TEST/bin:/usr/bin:/bin command -v nirudemo > /dev/null; then
  PATH=$TEST/bin:/usr/bin:/bin "$BIN" > "$TEST/saver-demo-none.log" 2>&1 & SAVER=$!
  logged_none() { grep -q 'nirudemo is not installed' "$TEST/saver-demo-none.log"; }
  wait_for logged_none || :
  kill -0 "$SAVER" || { cat "$TEST/saver-demo-none.log"; echo "FAIL the saver ended without nirudemo"; exit 1; }
  grep -q 'nirudemo is not installed; showing the dark scene' "$TEST/saver-demo-none.log" ||
    { cat "$TEST/saver-demo-none.log"; echo "FAIL a missing nirudemo was not logged"; exit 1; }
  xdotool key space; wait_gone
fi
# c64: draws at 50 frames a second within a small CPU budget, never falls
# back on a server with RENDER, leaves no shared memory behind, and a key
# still ends it.
printf 'scene = "c64"\n' > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
shm_before=$(ipcs -m | grep -c "$(id -un)" || :)
"$BIN" > "$TEST/saver-c64.log" 2>&1 & SAVER=$!
sleep 2
kill -0 "$SAVER" || { cat "$TEST/saver-c64.log"; echo "FAIL c64 ended"; exit 1; }
before=$(awk '{print $14+$15}' "/proc/$SAVER/stat")
sleep 4
after=$(awk '{print $14+$15}' "/proc/$SAVER/stat")
c64_cpu=$(( (after - before) * 100 / $(getconf CLK_TCK) / 4 ))
printf 'c64: %s%% of a core\n' "$c64_cpu"
[ "$c64_cpu" -lt 15 ] || { echo "FAIL c64 used $c64_cpu% of a core"; exit 1; }
grep -q 'dark scene' "$TEST/saver-c64.log" && { cat "$TEST/saver-c64.log"; echo "FAIL c64 fell back"; exit 1; }
xdotool key space; wait_gone
[ "$(ipcs -m | grep -c "$(id -un)" || :)" -le "$shm_before" ] || { ipcs -m; echo "FAIL c64 left shared memory"; exit 1; }
rm "$XDG_CONFIG_HOME/niruui/screensaver.toml"

# hifi and board without a sound server rest after their first frame (no
# CPU), noir runs its film within a budget; a key ends each.
for scene in hifi board noir; do
  printf 'scene = "%s"\n' "$scene" > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
  # The board's clock flips at a new minute: measure away from one.
  while [ "$(date +%S | sed 's/^0//')" -ge 50 ]; do sleep 1; done
  PULSE_SERVER=unix:$TEST/no-server "$BIN" > "$TEST/saver-$scene.log" 2>&1 & SAVER=$!
  sleep 3
  kill -0 "$SAVER" || { cat "$TEST/saver-$scene.log"; echo "FAIL $scene ended"; exit 1; }
  before=$(awk '{print $14+$15}' "/proc/$SAVER/stat")
  sleep 4
  after=$(awk '{print $14+$15}' "/proc/$SAVER/stat")
  scene_cpu=$(( (after - before) * 100 / $(getconf CLK_TCK) / 4 ))
  printf '%s: %s%% of a core\n' "$scene" "$scene_cpu"
  if [ "$scene" = noir ]; then
    [ "$scene_cpu" -lt 40 ] || { echo "FAIL noir used $scene_cpu% of a core"; exit 1; }
  else
    [ "$((after - before))" -le 1 ] || { echo "FAIL $scene used CPU at rest"; exit 1; }
  fi
  xdotool key space; wait_gone
done
rm "$XDG_CONFIG_HOME/niruui/screensaver.toml"

# A second saver cannot claim success when the first already owns the grabs.
"$BIN" > "$TEST/saver-first.log" 2>&1 & SAVER=$!
ready "$TEST/saver-first.log"
if "$BIN" > "$TEST/saver-second.log" 2>&1; then
  echo "FAIL second saver claimed success while input was grabbed" >&2
  exit 1
fi
grep -q 'cannot grab' "$TEST/saver-second.log" || { cat "$TEST/saver-second.log"; echo "FAIL failed grab was not diagnosed" >&2; exit 1; }
kill "$SAVER" 2>/dev/null || true
wait "$SAVER" 2>/dev/null || true
SAVER=
printf 'PASS: input, mouse, resize coverage, opacity hint, swallowed dismissal input, motion, CAVA silence pause, media follower, demo, c64, hifi, board and noir scenes and failed-grab handling\n'
