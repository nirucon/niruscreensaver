#!/bin/sh
# screensaver.toml with values that cannot be used: `--config` exits 1 and
# names each key, its value and what is allowed; the screensaver still runs
# with the defaults for those keys.
#
# usage: sh tests/config-check.sh NIRUSCREENSAVER_BINARY [DISPLAY]
# Its own Xvfb and config home; it never touches a real session.
# Its own process group: whatever it starts ends with it (tests/pgroup.sh).
# shellcheck disable=SC1091
. "$(dirname "$0")/pgroup.sh"
set -u
BIN=$1
display=${2:-:187}
T=$(mktemp -d)
export HOME="$T" XDG_CONFIG_HOME="$T/config" XDG_STATE_HOME="$T/state" DISPLAY="$display"
mkdir -p "$T/config/niruui"
CONF="$T/config/niruui/screensaver.toml"
SAVER=; XVFB=
cleanup() {
  [ -z "$SAVER" ] || { kill "$SAVER" 2>/dev/null; wait "$SAVER" 2>/dev/null; }
  [ -z "$XVFB" ] || { kill "$XVFB" 2>/dev/null; wait "$XVFB" 2>/dev/null; }
  rm -rf "$T"
}
trap cleanup EXIT INT TERM
fails=0
ok() { printf 'OK   %s\n' "$1"; }
bad() { printf 'FAIL %s\n' "$1"; fails=$((fails + 1)); }

printf 'scene = "aurora"\nidle_minutes = "ten"\nclock_size = 100.0\n' > "$CONF"
"$BIN" --config > "$T/out" 2> "$T/err"
rc=$?
if [ "$rc" -eq 1 ]; then ok "--config exits 1 on bad values"; else bad "--config exit $rc"; fi
if grep -q 'scene = "aurora": must be clock, ' "$T/err"; then ok "it names the scene and the allowed ones"; else bad "no scene message: $(cat "$T/err")"; fi
if grep -q 'idle_minutes = "ten": must be a whole number' "$T/err"; then ok "it names a wrong type"; else bad "no idle_minutes message"; fi
if grep -q '^clock size: 100$' "$T/out"; then ok "the good key applies"; else bad "clock_size not applied: $(cat "$T/out")"; fi

printf 'scene = "dark"\nscnee = "x"\n' > "$CONF"
"$BIN" --config > "$T/out" 2> "$T/err"
rc=$?
if [ "$rc" -eq 0 ] && [ ! -s "$T/err" ]; then ok "a good file with an unknown key exits 0"; else bad "good file: exit $rc, $(cat "$T/err")"; fi
if grep -q '^unknown keys (ignored): scnee$' "$T/out"; then ok "the unknown key is listed"; else bad "unknown key not listed"; fi

# The screensaver itself still runs with a bad value.
printf 'scene = "aurora"\n' > "$CONF"
Xvfb "$display" -screen 0 800x600x24 -nolisten tcp -noreset >/dev/null 2>&1 &
XVFB=$!
sleep 1.5
"$BIN" > "$T/saver.log" 2>&1 &
SAVER=$!
sleep 2.5
if kill -0 "$SAVER" 2>/dev/null; then ok "the screensaver runs with a bad value"; else bad "the screensaver exited: $(cat "$T/saver.log")"; fi
if grep -q 'scene = "aurora": must be .*; using the default' "$T/saver.log"; then ok "it says which key uses its default"; else bad "no warning: $(cat "$T/saver.log")"; fi
[ "$fails" -eq 0 ] || exit 1
echo "config check passed"
