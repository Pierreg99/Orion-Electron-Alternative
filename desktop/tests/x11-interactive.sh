#!/usr/bin/env bash
# Run only against the dedicated local CI fixture inside its own Xvfb display.
set -euo pipefail
binary="$(realpath "$1")"
log="$(mktemp)"
wm_log="$(mktemp)"
openbox >"$wm_log" 2>&1 &
wm=$!
app=""
cleanup() {
  if [[ -n "$app" ]]; then kill "$app" 2>/dev/null || true; fi
  kill "$wm" 2>/dev/null || true
  cat "$log" "$wm_log"
  rm -f "$log" "$wm_log"
}
trap cleanup EXIT
for i in $(seq 1 40); do
  wmctrl -m >/dev/null 2>&1 && break
  sleep .1
done
wmctrl -m
GDK_BACKEND=x11 "$binary" --interactive-smoke >"$log" 2>&1 &
app=$!
for i in $(seq 1 120); do
  grep -Fxq ORION_INTERACTIVE_READY "$log" && break
  kill -0 "$app" 2>/dev/null || break
  sleep .1
done
grep -Fxq ORION_INTERACTIVE_READY "$log"
wid="$(xdotool search --onlyvisible --pid "$app" --name '^ORION ULTRA Studio$' | head -n 1)"
test -n "$wid"
xdotool windowactivate --sync "$wid"
sleep .3
xdotool key --clearmodifiers Return
for i in $(seq 1 40); do
  grep -Fxq ORION_POPUP_DENIED "$log" && break
  sleep .1
done
# Real WM close message even if popup wasn't observed, so logs distinguish gates.
wmctrl -ic "$(printf '0x%x' "$wid")"
wait "$app"
app=""
for marker in ORION_INTERACTIVE_READY ORION_POPUP_DENIED ORION_NATIVE_CLOSE_REQUEST ORION_NATIVE_CLOSE_STOPPED ORION_INTERACTIVE_SMOKE_OK; do
  test "$(grep -Fxc "$marker" "$log")" = 1
done
