#!/usr/bin/env bash
# Run Rust workspace verification (fmt, clippy, test) and append a durable log
# under .claw/ for post-mortems when a run is killed, times out, or fails.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/.claw"
LOG="$LOG_DIR/verification-run-log.txt"
mkdir -p "$LOG_DIR"
STAMP="$(date -Iseconds 2>/dev/null || date)"

log() {
  printf '%s\n' "$*" >>"$LOG"
}

on_signal() {
  local sig=$1
  log ""
  log "===== $STAMP INTERRUPTED: caught signal $sig (e.g. timeout, Ctrl+C, OOM killer) ====="
  exit 130
}

trap 'on_signal INT' INT
trap 'on_signal TERM' TERM

log ""
log "##############################################################################"
log "===== $STAMP verify_rust_workspace_logged START ====="
log "host: $(uname -a 2>/dev/null || true)"
log "cwd:  $ROOT/rust"

cd "$ROOT/rust" || {
  log "FATAL: cannot cd to $ROOT/rust"
  exit 1
}

run_step() {
  local name=$1
  shift
  log ""
  log "--- $STAMP STEP: $name ---"
  log "cmd: $*"
  if "$@" >>"$LOG" 2>&1; then
    log "RESULT: OK  step=$name  exit=0"
    return 0
  fi
  local ec=$?
  log "RESULT: FAIL step=$name  exit=$ec"
  log "Hint: scroll up in this file for the failing command output."
  return "$ec"
}

ec=0
run_step "cargo_fmt_check" cargo fmt --all -- --check || ec=1
if [[ $ec -eq 0 ]]; then
  run_step "cargo_clippy" cargo clippy --workspace --all-targets -- -D warnings || ec=1
fi
if [[ $ec -eq 0 ]]; then
  run_step "cargo_test_workspace" cargo test --workspace || ec=1
fi

log ""
if [[ $ec -eq 0 ]]; then
  log "===== $STAMP verify_rust_workspace_logged COMPLETE (all steps passed) ====="
else
  log "===== $STAMP verify_rust_workspace_logged COMPLETE (one or more steps failed, exit=$ec) ====="
fi
exit "$ec"
