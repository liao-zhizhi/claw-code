# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Detected stack
- Languages: Rust.
- Frameworks: none detected from the supported starter markers.

## Verification
- Run Rust verification from `rust/`: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- To capture failures or **interrupted runs** (signal, timeout) in a local log: `./scripts/verify_rust_workspace_logged.sh` → appends to `.claw/verification-run-log.txt` (gitignored).
- Root Python porting tests (same as CI): from repo root, `python3 -m unittest discover -s tests -p 'test_*.py'`. Optional: `pip install -r scripts/requirements-dev.txt` then `pytest tests/ -q`.
- Keep HTTP `timeout_ms` in `cuican` config comfortably **above** `CUICAN_POST_TOOL_STALL_SECS` so the client does not abort before the post-tool stall window elapses.
- `src/` and `tests/` are both present; update both surfaces together when behavior changes.

## Repository shape
- `rust/` contains the Rust workspace and active CLI/runtime implementation.
- `src/` contains source files that should stay consistent with generated guidance and tests.
- `tests/` contains validation surfaces that should be reviewed alongside code changes.

## Working agreement
- Prefer small, reviewable changes and keep generated bootstrap files aligned with actual repo workflows.
- Keep shared defaults in `.claude.json`; reserve `.claude/settings.local.json` for machine-local overrides.
- Do not overwrite existing `CLAUDE.md` content automatically; update it intentionally when repo workflows change.

## `cuican` stability tuning (optional)
- `CUICAN_POST_TOOL_STALL_SECS`: seconds to wait for the first stream event after a tool result (default **120**, allowed **30–900**). Prevents false “stall” aborts on slow APIs without allowing unbounded hangs.
- `CUICAN_AGENT_MAX_ITERATIONS`: sub-agent model↔tool loop limit (default **96**, allowed **8–512**).
