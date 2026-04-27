# CuicanAI

<p align="center">
  <a href="https://github.com/ultraworkers/claw-code">ultraworkers/claw-code</a>
  ·
  <a href="./USAGE.md">Usage</a>
  ·
  <a href="./rust/README.md">Rust workspace</a>
  ·
  <a href="./PARITY.md">Parity</a>
  ·
  <a href="./ROADMAP.md">Roadmap</a>
  ·
  <a href="https://discord.gg/5TUQKqFWd">UltraWorkers Discord</a>
</p>

<p align="center">
  <a href="https://star-history.com/#ultraworkers/claw-code&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=ultraworkers/claw-code&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=ultraworkers/claw-code&type=Date" />
      <img alt="Star history for ultraworkers/claw-code" src="https://api.star-history.com/svg?repos=ultraworkers/claw-code&type=Date" width="600" />
    </picture>
  </a>
</p>

<p align="center">
  <img src="assets/claw-hero.jpeg" alt="CuicanAI" width="300" />
</p>

CuicanAI is the public Rust implementation of the `cuican` CLI agent harness.
The canonical implementation lives in [`rust/`](./rust), and the current source of truth for this repository is **ultraworkers/claw-code**.

> [!IMPORTANT]
> Start with [`USAGE.md`](./USAGE.md) for build, auth, CLI, session, and parity-harness workflows. Make `cuican doctor` your first health check after building, use [`rust/README.md`](./rust/README.md) for crate-level details, read [`PARITY.md`](./PARITY.md) for the current Rust-port checkpoint, and see [`docs/container.md`](./docs/container.md) for the container-first workflow.

## Current repository shape

- **`rust/`** — canonical Rust workspace and the `cuican` CLI binary
- **`cuican-hub/`** — Tauri desktop app (community hub: profiles, pairing, tasks); see [`cuican-hub/README.md`](./cuican-hub/README.md)
- **`USAGE.md`** — task-oriented usage guide for the current product surface
- **`PARITY.md`** — Rust-port parity status and migration notes
- **`ROADMAP.md`** — active roadmap and cleanup backlog
- **`PHILOSOPHY.md`** — project intent and system-design framing
- **`CONTRIBUTING.md`** — how to run tests, submit changes, and report issues
- **`src/` + `tests/`** — companion Python/reference workspace and audit helpers; not the primary runtime surface

## Quick start

> [!NOTE]
> [!WARNING]
> **`cargo install claw-code` installs the wrong thing.** The `claw-code` crate on crates.io is a deprecated stub that places `claw-code-deprecated.exe` — not `cuican`. Running it only prints `"claw-code has been renamed to agent-code"`. **Do not use `cargo install claw-code`.** Either build from source (this repo) or install the upstream binary:
> ```bash
> cargo install agent-code   # upstream binary — installs 'agent.exe' (Windows) / 'agent' (Unix), NOT 'agent-code'
> ```
> This repo (`ultraworkers/claw-code`) is **build-from-source only** — follow the steps below.

```bash
# 1. Clone and build
git clone https://github.com/ultraworkers/claw-code
cd claw-code/rust
cargo build --workspace

# 1.5. Verify formatting, lint, and tests
cd ..
./scripts/verify-rust.sh

# 2. Set your API key (Anthropic API key — not a Claude subscription)
export ANTHROPIC_API_KEY="sk-ant-..."

# 3. Verify everything is wired correctly
./target/debug/cuican doctor

# 4. Run a prompt
./target/debug/cuican prompt "say hello"
```

> [!NOTE]
> **Windows (PowerShell):** the binary is `cuican.exe`, not `cuican`. Use `.\target\debug\cuican.exe` or run `cargo run -- prompt "say hello"` to skip the path lookup.

### Windows setup

**PowerShell is a supported Windows path.** Use whichever shell works for you. The common onboarding issues on Windows are:

1. **Install Rust first** — download from <https://rustup.rs/> and run the installer. Close and reopen your terminal when it finishes.
2. **Verify Rust is on PATH:**
   ```powershell
   cargo --version
   ```
   If this fails, reopen your terminal or run the PATH setup from the Rust installer output, then retry.
3. **Clone and build** (works in PowerShell, Git Bash, or WSL):
   ```powershell
   git clone https://github.com/ultraworkers/claw-code
   cd claw-code/rust
   cargo build --workspace
   ```
4. **Run** (PowerShell — note `.exe` and backslash):
   ```powershell
   $env:ANTHROPIC_API_KEY = "sk-ant-..."
   .\target\debug\cuican.exe prompt "say hello"
   ```

**Git Bash / WSL** are optional alternatives, not requirements. If you prefer bash-style paths (`/c/Users/you/...` instead of `C:\Users\you\...`), Git Bash (ships with Git for Windows) works well. In Git Bash, the `MINGW64` prompt is expected and normal — not a broken install.

> [!NOTE]
> **Auth:** cuican requires an **API key** (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, etc.) — Claude subscription login is not a supported auth path.

Run the workspace test suite:

```bash
cd rust
cargo test --workspace
```

## Linux downloads: Debian package vs AppImage

GitHub **Releases** (see [`.github/workflows/release.yml`](./.github/workflows/release.yml)) publish two kinds of Linux x86_64 artifacts. They are **not** equivalent:

| Artifact | What it contains |
| --- | --- |
| **`.deb`** (via `cargo-deb`) | **`cuican`** (CLI), **`cuican-setup`** (Tauri setup GUI), and **`cuican-hub`** (Tauri community hub) — all installed under `/usr/local/bin/` when you install the package. |
| **`.AppImage`** | **`cuican` CLI only**. It does **not** include the graphical setup app or Cuican Hub. |

**Why it matters:** If you want the **Hub desktop** (profiles, pairing, local REST API for `/hub` and `/task`), use the **`.deb`** on Debian/Ubuntu-based systems, or **build from source** (`npm run tauri -- dev` / `npm run tauri:build` in [`cuican-hub/`](./cuican-hub); see [`cuican-hub/README.md`](./cuican-hub/README.md)). The portable AppImage path is aimed at “CLI only” installs and keeps the bundle small and free of extra GTK/WebKit runtime packaging for the Tauri apps.

**How releases are versioned:** Prefer **pushing a `v*` Git tag** to run [`.github/workflows/release.yml`](./.github/workflows/release.yml) — artifact names use the tag (for example `cuican-v0.2.0-x86_64.AppImage`). If you use **Actions → Release → Run workflow** (manual `workflow_dispatch`), you **must** set the **version** input to a semver-style label (e.g. `v0.2.0`) so filenames do not fall back to the branch name. Manual runs still require a non-empty version string (workflow default is `v0.2.0`).

## Install from source (full suite)

For all components from a checkout, use [`scripts/build-deb.sh`](./scripts/build-deb.sh) (requires `cargo-deb`, Node, and Tauri system libraries) or follow [`cuican-hub/README.md`](./cuican-hub/README.md) and [`rust/README.md`](./rust/README.md) to build individually.

### First-run data directory (`~/.config/cuicanai`)

Memory and interaction sidecars default to `~/.config/cuicanai/` under your home directory (Lance DB, JSON files). Create the tree once with:

```bash
./scripts/claw-init.sh
```

This creates `exact_memory.json`, `dream_cards.json`, `interaction_log.json`, and a minimal `settings.json` (under `CUICAN_CONFIG_HOME` when set (fallback `CLAW_CONFIG_HOME`), otherwise the same folder). The Lance store `learning.lancedb` appears when the CLI first opens learning memory.

## Dual-track memory (REPL)

When the CLI initializes `MemoryBundle` successfully, each user message is prefixed with a **fusion** block built from the **exact** rail (curated JSON facts) plus **learning** rail snippets (LanceDB rows above the retrieval importance floor). After each assistant reply, the last turn can be written to Lance and the JSONL interaction log (when memory logging is enabled for that session).

| Path / topic | Default location | Notes |
| --- | --- | --- |
| Exact rail | `~/.config/cuicanai/exact_memory.json` | Lossless-ish facts; always injected when non-empty. |
| Learning rail | `~/.config/cuicanai/learning.lancedb` | Vector table + `importance`; rows below `min_retrieval_importance` (default **0.3**) are skipped in retrieval. |
| Dream cards | `~/.config/cuicanai/dream_cards.json` | Pending hypotheses from `/dream`. |
| Interaction log | `~/.config/cuicanai/interaction_log.json` | JSONL; lines from automatic turn logging may include `learning_memory_id` for `/learning feedback`. |
| Runtime settings | `$CUICAN_CONFIG_HOME/settings.json` or `~/.config/cuicanai/settings.json` | Top-level JSON **object** (often `{}`). |

### Slash commands (inside `cuican` REPL)

| Command | Purpose |
| --- | --- |
| `/exact add <text>` | Append a note payload to exact memory. |
| `/exact list` | Show indexed exact entries (`/exact rm <index>` removes one). |
| `/learning feedback +` / `/learning feedback -` | Adjust Lance row importance for the latest interaction that recorded a `learning_memory_id`, with a fallback that bumps recent rows. |
| `/dream` | Run the dream heuristic (may append hypothesis cards; see `/cards`). |
| `/cards` | List pending dream cards (indices match `/approve` / `/reject`). |
| `/approve <index>` | Promote a pending card into exact memory as structured JSON. |
| `/reject <index>` | Drop a pending card. |
| `/purge` | Delete learning rows with `importance < 0.2` (manual cleanup; auto-purge uses the same threshold on a turn counter). |

### Environment variables

| Variable | Role |
| --- | --- |
| `CUICAN_CONFIG_HOME` | Directory for `settings.json` / `settings.local.json` when you do not want them under `~/.config/cuicanai`. **Memory JSON/Lance paths still use `~/.config/cuicanai`** unless you change code-level defaults. |
| `CUICAN_MINILM_ONNX` | Path to the MiniLM ONNX model (enables meaningful learning retrieval embeddings). |
| `CUICAN_MINILM_TOKENIZER` | Path to `tokenizer.json` for MiniLM. |

### Manual test plan (dual-track)

Use a throwaway `HOME` or backup `~/.config/cuicanai` before destructive checks.

1. **Exact rail injection** — Run `./scripts/claw-init.sh`, start `cuican`, run `/exact add Remember: my codename is BLUE`. Send a normal user message. Confirm the model request (or debug logging) includes an **Exact memory** section listing that fact; remove with `/exact list` then `/exact rm 0` if desired.
2. **Learning auto-log + retrieval** — Complete at least one full user/assistant turn with memory enabled. Inspect `~/.config/cuicanai/interaction_log.json` for a new line; confirm `~/.config/cuicanai/learning.lancedb` exists. Ask a follow-up question related to the prior answer; confirm the fusion block includes **Learning memory (retrieved)** when embeddings are available (`CUICAN_MINILM_*`), or that rows still exist in the table when queried via tooling.
3. **`/dream` cards** — After several learning rows exist, run `/dream`, then `/cards`. Expect non-empty pending entries when the heuristic finds patterns (otherwise the command may report an offline cycle with nothing new yet).
4. **`/approve` into exact** — With pending cards from step 3, run `/approve 0`, then `/exact list` and confirm a new entry tagged from the dream promotion path.
5. **Low importance and `/purge`** — Use `/learning feedback -` repeatedly (or tooling) to push a row’s importance below **0.2**, then run `/purge` and confirm the reported delete count increases; rows between **0.2** and **0.3** may remain on disk but stay excluded from retrieval (default floor **0.3**).

## Documentation map

- [`scripts/claw-init.sh`](./scripts/claw-init.sh) — bootstrap `~/.config/cuicanai` and default `settings.json`
- [`USAGE.md`](./USAGE.md) — quick commands, auth, sessions, config, parity harness
- [`rust/README.md`](./rust/README.md) — crate map, CLI surface, features, workspace layout
- [`cuican-hub/README.md`](./cuican-hub/README.md) — Hub dev, env vars, mock tests, packaging
- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — tests, PRs, issue reporting
- [`PARITY.md`](./PARITY.md) — parity status for the Rust port
- [`rust/MOCK_PARITY_HARNESS.md`](./rust/MOCK_PARITY_HARNESS.md) — deterministic mock-service harness details
- [`ROADMAP.md`](./ROADMAP.md) — active roadmap and open cleanup work
- [`PHILOSOPHY.md`](./PHILOSOPHY.md) — why the project exists and how it is operated
- [`docs/business-agent-roadmap.md`](./docs/business-agent-roadmap.md) — practical path to a business-understanding agent
- [`docs/business-governance-checklist.md`](./docs/business-governance-checklist.md) — guardrails before enabling write actions

### Cuican Hub (quick start)

Hub-related CLI flows (when Hub is running and **`CUICAN_HUB_USER_ID`** is set) include:

- **智能冲突检测（v0.3.0）** — After **`/clarify finalize`**, the API may return **`conflicts`**; the CLI highlights warnings and asks **`y`/`n`** before showing the full requirement (see [`USAGE.md`](./USAGE.md) *Requirement clarification*).
- **自动依赖推理（v0.3.0）** — **`/task propose`** / **`/task new`** get tasks with **`depends_on`**, a **Mermaid** flowchart with **dependency arrows**, and persisted **`dependencies`** on publish (see [`USAGE.md`](./USAGE.md) *Task decomposition*).

From the `cuican-hub/` directory, use the npm script named **`tauri`** and pass **`dev`** to the Tauri CLI (the extra `--` separates npm args from the subcommand):

```bash
cd cuican-hub
npm install
npm run tauri -- dev
```

`package.json` defines `"tauri": "tauri"` only; there is no `npm run tauri:dev` alias. Production-style builds: `npm run tauri:build` (see [`cuican-hub/README.md`](./cuican-hub/README.md)).

## Ecosystem

CuicanAI is built in the open alongside the broader UltraWorkers toolchain:

- [clawhip](https://github.com/Yeachan-Heo/clawhip)
- [oh-my-openagent](https://github.com/code-yeongyu/oh-my-openagent)
- [oh-my-claudecode](https://github.com/Yeachan-Heo/oh-my-claudecode)
- [oh-my-codex](https://github.com/Yeachan-Heo/oh-my-codex)
- [UltraWorkers Discord](https://discord.gg/5TUQKqFWd)

## Ownership / affiliation disclaimer

- This repository does **not** claim ownership of the original Claude Code source material.
- This repository is **not affiliated with, endorsed by, or maintained by Anthropic**.
