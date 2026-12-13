#!/usr/bin/env bash
# Headless boot smoke test: start apollo-sim under a virtual display and
# verify it survives SMOKE_SECONDS of runtime.
#
# Exit codes:
#   0 - the binary was still alive when the timer fired (or exited 0 first)
#   1 - the binary crashed/panicked before the timer (log is printed)
#   2 - prerequisites missing (no xvfb-run, no built binary)
#
# Requirements:
#   - xvfb (provides xvfb-run):  sudo apt install xvfb
#   - a built binary:            cargo build --bin apollo-sim
#                               (honors $CARGO_TARGET_DIR, default ./target)
#   - run from anywhere; the script cds to the repo root because the binary
#     resolves assets/ (Comanche055 ROM, fonts) relative to the CWD.
#
# Software rendering: set WGPU_BACKEND=gl and LIBGL_ALWAYS_SOFTWARE=1 when
# no GPU is present (CI does this with llvmpipe).
set -u

SMOKE_SECONDS="${SMOKE_SECONDS:-10}"
BIN="${CARGO_TARGET_DIR:-target}/debug/apollo-sim"

if [ ! -x "$BIN" ]; then
    echo "headless-smoke: no binary at $BIN - run 'cargo build --bin apollo-sim' first" >&2
    exit 2
fi
if ! command -v xvfb-run >/dev/null 2>&1; then
    echo "headless-smoke: xvfb-run not found - install xvfb" >&2
    exit 2
fi

cd "$(dirname "$0")/.."

LOG="$(mktemp)"
# timeout exits 124 when it kills a still-running process: that is the
# success case (the sim survived the window). Anything else is a real exit.
timeout "$SMOKE_SECONDS" xvfb-run -a -s "-screen 0 1280x800x24" "$BIN" >"$LOG" 2>&1
rc=$?
cat "$LOG"
rm -f "$LOG"

if [ "$rc" -eq 124 ] || [ "$rc" -eq 0 ]; then
    echo "headless-smoke: OK (alive after ${SMOKE_SECONDS}s, rc=$rc)"
    exit 0
fi
echo "headless-smoke: FAILED (rc=$rc before ${SMOKE_SECONDS}s)" >&2
exit 1