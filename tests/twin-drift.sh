#!/bin/sh
# The verbatim NIRULOCK twins (CAVA, palette, audio detector, panel, quotes
# and the built-in quote collections) must match the pinned NIRULOCK commit.
# Only the "// Twin of" header lines, which exist only here, are ignored.
# The pin is a full commit SHA, never a tag: old release tags are pruned
# (only the newest two releases are kept), a commit stays reachable.
set -eu
SOURCE=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
PIN=${NIRULOCK_COMMIT:-$(cat "$SOURCE/tests/nirulock-commit")}
case "$PIN" in
  *[!0-9a-f]*) PIN_OK=no ;;
  *) [ "${#PIN}" -eq 40 ] && PIN_OK=yes || PIN_OK=no ;;
esac
if [ "$PIN_OK" != yes ]; then
  printf 'FAIL: tests/nirulock-commit must hold a full 40-character commit SHA, not %s\n' "$PIN" >&2
  exit 1
fi
TEST=$(mktemp -d)
trap 'rm -rf "$TEST"' EXIT
status=0
COLLECTIONS="havamal-en havamal-sv stoic-en stoic-sv"
files="src/cava.rs src/palette.rs src/audio.rs src/visual.rs src/quotes.rs src/sid.rs src/music.rs src/reason.rs"
for name in $COLLECTIONS; do files="$files quotes/$name.txt"; done
files="$files quotes/SOURCES.md"
for file in $files; do
  curl -fsSL --retry 3 "https://raw.githubusercontent.com/nirucon/nirulock/$PIN/$file" > "$TEST/upstream"
  # The two header lines are the only difference allowed.
  sed '1,2{/^\/\/ /d;}' "$SOURCE/$file" > "$TEST/local"
  if ! diff -u "$TEST/upstream" "$TEST/local" > "$TEST/diff"; then
    cat "$TEST/diff"
    printf 'FAIL: %s drifted from nirulock %s; change both repositories\n' "$file" "$PIN" >&2
    status=1
  fi
done
# Every built-in collection here is checked above.
for path in "$SOURCE"/quotes/*.txt; do
  case " $COLLECTIONS " in
    *" $(basename "$path" .txt) "*) ;;
    *) printf 'FAIL: %s is not in the twin list\n' "$path" >&2; status=1 ;;
  esac
done
[ "$status" -eq 0 ] && printf 'PASS: the shared files match nirulock %s\n' "$PIN"
exit "$status"
