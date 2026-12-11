#!/bin/sh
# The ascii scene types its banner and line one character at a time and
# redraws everything typed so far on an exposure. Both must put every
# character on the same pixels, which are also where NIRULOCK's ascii
# layout draws them (NIRUKIT's pen positions; 0.25.1 and older placed
# column c at c times a rounded advance).
#
# For each case (monitor size, font size; one fractional) the saver is
# started, an exposure forces a full redraw during the typing, and once the
# typing is done the screen is captured a few times (the cursor blinks);
# then an exposure forces a full redraw and it is captured again. One
# capture of each side must be pixel-identical.
#
# usage: sh tests/ascii-repaint.sh NIRUSCREENSAVER_BINARY [FIRST_DISPLAY]
# Its own Xvfb and config home; it never touches a real session.
# shellcheck disable=SC1091
. "$(dirname "$0")/pgroup.sh"
set -u
BIN=$(readlink -f "$1")
n=${2:-:189}
n=${n#:}
for tool in Xvfb xdotool xwd xrefresh python3; do
  command -v "$tool" >/dev/null || { echo "SKIP: $tool missing"; exit 77; }
done
T=$(mktemp -d)
SAVER=; XVFB=
stop() {
  [ -z "$SAVER" ] || { kill "$SAVER" 2>/dev/null; wait "$SAVER" 2>/dev/null; }
  [ -z "$XVFB" ] || { kill "$XVFB" 2>/dev/null; wait "$XVFB" 2>/dev/null; }
  SAVER=; XVFB=
}
cleanup() { stop; rm -rf "$T"; }
trap cleanup EXIT INT TERM
fails=0
# The fixture-free spectrum: never an installed NIRUAUVI.
export NIRUAUVI_BIN="$T/no-niruauvi"

# Capture the root window COUNT times, 0.2 s apart, as PREFIX.N.xwd.
shots() { # PREFIX COUNT
  i=0
  while [ "$i" -lt "$2" ]; do
    xwd -root -silent > "$1.$i.xwd"
    i=$((i + 1))
    sleep 0.2
  done
}

# The saver is up: its window has the input focus.
focused() {
  [ "$(xdotool getwindowname "$(xdotool getwindowfocus 2>/dev/null)" 2>/dev/null)" = NIRUSCREENSAVER ]
}

run_case() { # NAME GEOMETRY FONT_SIZE [FONT_FILE]
  while [ -e "/tmp/.X11-unix/X$n" ] || [ -e "/tmp/.X$n-lock" ]; do n=$((n + 1)); done
  export DISPLAY=":$n" HOME="$T/$1" XDG_CONFIG_HOME="$T/$1/config" XDG_STATE_HOME="$T/$1/state"
  export XDG_CACHE_HOME="$T/$1/cache" XDG_RUNTIME_DIR="$T/$1/run"
  mkdir -p "$XDG_CONFIG_HOME/niruui" "$XDG_STATE_HOME" "$XDG_CACHE_HOME" "$XDG_RUNTIME_DIR"
  chmod 700 "$XDG_RUNTIME_DIR"
  { [ -z "${4:-}" ] || printf 'font_path = "%s"\n' "$4"
    printf 'scene = "ascii"\nfont_size = %s\n' "$3"
  } > "$XDG_CONFIG_HOME/niruui/screensaver.toml"
  Xvfb "$DISPLAY" -screen 0 "$2" -nolisten tcp -noreset >/dev/null 2>&1 &
  XVFB=$!
  sleep 1.5
  "$BIN" > "$T/$1.log" 2>&1 &
  SAVER=$!
  i=0
  until focused; do
    i=$((i + 1))
    if [ "$i" -gt 100 ] || ! kill -0 "$SAVER" 2>/dev/null; then
      echo "FAIL $1: the saver did not start: $(cat "$T/$1.log")"
      fails=$((fails + 1)); stop; return
    fi
    sleep 0.1
  done
  # A full redraw in the middle of the banner's typing.
  sleep 1.5
  xrefresh
  # The typing takes about seven seconds; then only the cursor blinks for
  # a minute.
  # Wait well past that: a slow CI runner types late.
  sleep 14
  shots "$T/$1.typed" 6
  xrefresh
  sleep 0.5
  shots "$T/$1.whole" 6
  kill -0 "$SAVER" 2>/dev/null || { echo "FAIL $1: the saver exited"; fails=$((fails + 1)); }
  stop
  if python3 -I - "$T/$1" <<'P'; then
import glob, struct, sys
def pixels(path):
    data = open(path, "rb").read()
    header, ncolors = struct.unpack(">I", data[0:4])[0], struct.unpack(">I", data[76:80])[0]
    return data[header + ncolors * 12:]
typed = [pixels(p) for p in sorted(glob.glob(sys.argv[1] + ".typed.*.xwd"))]
whole = [pixels(p) for p in sorted(glob.glob(sys.argv[1] + ".whole.*.xwd"))]
# Something is drawn: the banner is far more than a few thousand pixels.
words = [typed[0][i:i + 4] for i in range(0, len(typed[0]), 4)]
bg = max(set(words[::97]), key=words[::97].count)
ink = sum(1 for w in words if w != bg)
if ink < 5000:
    print(f"only {ink} pixels drawn: no banner")
    sys.exit(1)
if any(a == b for a in typed for b in whole):
    sys.exit(0)
best = min(sum(1 for i in range(0, len(a), 4) if a[i:i + 4] != b[i:i + 4]) for a in typed[:2] for b in whole[:2])
width = struct.unpack(">I", open(sorted(glob.glob(sys.argv[1] + ".typed.*.xwd"))[0], "rb").read()[16:20])[0]
diff = [i // 4 for i in range(0, len(typed[0]), 4) if typed[0][i:i + 4] != whole[0][i:i + 4]]
if diff:
    xs = [d % width for d in diff]
    ys = [d // width for d in diff]
    print(f"first pair differs in x {min(xs)}..{max(xs)}, y {min(ys)}..{max(ys)}")
print(f"no typed capture matches a redrawn one ({best} pixels differ at least)")
sys.exit(1)
P
    echo "OK   $1: typed and redrawn text are pixel-identical"
  else
    echo "FAIL $1: typed and redrawn text differ"
    [ -z "${ASCII_REPAINT_KEEP:-}" ] || { mkdir -p "$ASCII_REPAINT_KEEP"; cp "$T/$1".*.xwd "$ASCII_REPAINT_KEEP/"; }
    fails=$((fails + 1))
  fi
}

# The default font, and DejaVu Sans Mono (whose glyphs reach into the
# next cell) when it is installed.
run_case wide 1920x1080x24 22
run_case fractional 1366x768x24 13.7
for dejavu in /usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf /usr/share/fonts/TTF/DejaVuSansMono.ttf; do
  [ -f "$dejavu" ] || continue
  run_case dejavu-wide 1920x1080x24 22 "$dejavu"
  run_case dejavu-fractional 1366x768x24 13.7 "$dejavu"
  break
done
[ "$fails" -eq 0 ] || exit 1
echo "ascii repaint check passed"
