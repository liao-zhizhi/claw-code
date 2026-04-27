# CuicanAI Usage

This guide covers the current Rust workspace under `rust/` and the `cuican` CLI binary. If you are brand new, make the doctor health check your first run: start `cuican`, then run `/doctor`.

## Quick-start health check

Run this before prompts, sessions, or automation:

```bash
./scripts/verify-rust.sh
```

Or run the checks manually:

```bash
cd rust
cargo build --workspace
./target/debug/cuican
# first command inside the REPL
/doctor
```

`/doctor` is the built-in setup and preflight diagnostic. Once you have a saved session, you can rerun it with `./target/debug/cuican --resume latest /doctor`.

## Prerequisites

- Rust toolchain with `cargo`
- One of:
  - `ANTHROPIC_API_KEY` for direct API access
  - `ANTHROPIC_AUTH_TOKEN` for bearer-token auth
- Optional: `ANTHROPIC_BASE_URL` when targeting a proxy or local service

## Install / build the workspace

```bash
cd rust
cargo build --workspace
```

The CLI binary is available at `rust/target/debug/cuican` after a debug build. Make the doctor check above your first post-build step.

## Quick start

### First-run doctor check

```bash
cd rust
./target/debug/cuican
/doctor
```

### Interactive REPL

```bash
cd rust
./target/debug/cuican
```

### One-shot prompt

```bash
cd rust
./target/debug/cuican prompt "summarize this repository"
```

### Shorthand prompt mode

```bash
cd rust
./target/debug/cuican "explain rust/crates/runtime/src/lib.rs"
```

### JSON output for scripting

```bash
cd rust
./target/debug/cuican --output-format json prompt "status"
```

## Model and permission controls

```bash
cd rust
./target/debug/cuican --model sonnet prompt "review this diff"
./target/debug/cuican --permission-mode read-only prompt "summarize Cargo.toml"
./target/debug/cuican --permission-mode workspace-write prompt "update README.md"
./target/debug/cuican --allowedTools read,glob "inspect the runtime crate"
```

Supported permission modes:

- `read-only`
- `workspace-write`
- `danger-full-access`

Model aliases currently supported by the CLI:

- `opus` → `claude-opus-4-6`
- `sonnet` → `claude-sonnet-4-6`
- `haiku` → `claude-haiku-4-5-20251213`

## Authentication

### API key

```bash
export ANTHROPIC_API_KEY="sk-ant-..."
```

### OAuth

```bash
cd rust
export ANTHROPIC_AUTH_TOKEN="anthropic-oauth-or-proxy-bearer-token"
```

### Which env var goes where

`cuican` accepts two Anthropic credential env vars and they are **not interchangeable** — the HTTP header Anthropic expects differs per credential shape. Putting the wrong value in the wrong slot is the most common 401 we see.

| Credential shape | Env var | HTTP header | Typical source |
|---|---|---|---|
| `sk-ant-*` API key | `ANTHROPIC_API_KEY` | `x-api-key: sk-ant-...` | [console.anthropic.com](https://console.anthropic.com) |
| OAuth access token (opaque) | `ANTHROPIC_AUTH_TOKEN` | `Authorization: Bearer ...` | an Anthropic-compatible proxy or OAuth flow that mints bearer tokens |
| OpenRouter key (`sk-or-v1-*`) | `OPENAI_API_KEY` + `OPENAI_BASE_URL=https://openrouter.ai/api/v1` | `Authorization: Bearer ...` | [openrouter.ai/keys](https://openrouter.ai/keys) |

**Why this matters:** if you paste an `sk-ant-*` key into `ANTHROPIC_AUTH_TOKEN`, Anthropic's API will return `401 Invalid bearer token` because `sk-ant-*` keys are rejected over the Bearer header. The fix is a one-line env var swap — move the key to `ANTHROPIC_API_KEY`. Recent `cuican` builds detect this exact shape (401 + `sk-ant-*` in the Bearer slot) and append a hint to the error message pointing at the fix.

**If you meant a different provider:** if `cuican` reports missing Anthropic credentials but you already have `OPENAI_API_KEY`, `XAI_API_KEY`, or `DASHSCOPE_API_KEY` exported, you most likely forgot to prefix the model name with the provider's routing prefix. Use `--model openai/gpt-4.1-mini` (OpenAI-compat / OpenRouter / Ollama), `--model grok` (xAI), or `--model qwen-plus` (DashScope) and the prefix router will select the right backend regardless of the ambient credentials. The error message now includes a hint that names the detected env var.

## Local Models

`cuican` can talk to local servers and provider gateways through either Anthropic-compatible or OpenAI-compatible endpoints. Use `ANTHROPIC_BASE_URL` with `ANTHROPIC_AUTH_TOKEN` for Anthropic-compatible services, or `OPENAI_BASE_URL` with `OPENAI_API_KEY` for OpenAI-compatible services.

### Anthropic-compatible endpoint

```bash
export ANTHROPIC_BASE_URL="http://127.0.0.1:8080"
export ANTHROPIC_AUTH_TOKEN="local-dev-token"

cd rust
./target/debug/cuican --model "claude-sonnet-4-6" prompt "reply with the word ready"
```

### OpenAI-compatible endpoint

```bash
export OPENAI_BASE_URL="http://127.0.0.1:8000/v1"
export OPENAI_API_KEY="local-dev-token"

cd rust
./target/debug/cuican --model "qwen2.5-coder" prompt "reply with the word ready"
```

### Ollama

```bash
export OPENAI_BASE_URL="http://127.0.0.1:11434/v1"
unset OPENAI_API_KEY

cd rust
./target/debug/cuican --model "llama3.2" prompt "summarize this repository in one sentence"
```

### OpenRouter

```bash
export OPENAI_BASE_URL="https://openrouter.ai/api/v1"
export OPENAI_API_KEY="sk-or-v1-..."

cd rust
./target/debug/cuican --model "openai/gpt-4.1-mini" prompt "summarize this repository in one sentence"
```

### Alibaba DashScope (Qwen)

For Qwen models via Alibaba's native DashScope API (higher rate limits than OpenRouter):

```bash
export DASHSCOPE_API_KEY="sk-..."

cd rust
./target/debug/cuican --model "qwen/qwen-max" prompt "hello"
# or bare:
./target/debug/cuican --model "qwen-plus" prompt "hello"
```

Model names starting with `qwen/` or `qwen-` are automatically routed to the DashScope compatible-mode endpoint (`https://dashscope.aliyuncs.com/compatible-mode/v1`). You do **not** need to set `OPENAI_BASE_URL` or unset `ANTHROPIC_API_KEY` — the model prefix wins over the ambient credential sniffer.

Reasoning variants (`qwen-qwq-*`, `qwq-*`, `*-thinking`) automatically strip `temperature`/`top_p`/`frequency_penalty`/`presence_penalty` before the request hits the wire (these params are rejected by reasoning models).

## Supported Providers & Models

`cuican` has three built-in provider backends. The provider is selected automatically based on the model name, falling back to whichever credential is present in the environment.

### Provider matrix

| Provider | Protocol | Auth env var(s) | Base URL env var | Default base URL |
|---|---|---|---|---|
| **Anthropic** (direct) | Anthropic Messages API | `ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN` | `ANTHROPIC_BASE_URL` | `https://api.anthropic.com` |
| **xAI** | OpenAI-compatible | `XAI_API_KEY` | `XAI_BASE_URL` | `https://api.x.ai/v1` |
| **OpenAI-compatible** | OpenAI Chat Completions | `OPENAI_API_KEY` | `OPENAI_BASE_URL` | `https://api.openai.com/v1` |
| **DashScope** (Alibaba) | OpenAI-compatible | `DASHSCOPE_API_KEY` | `DASHSCOPE_BASE_URL` | `https://dashscope.aliyuncs.com/compatible-mode/v1` |

The OpenAI-compatible backend also serves as the gateway for **OpenRouter**, **Ollama**, and any other service that speaks the OpenAI `/v1/chat/completions` wire format — just point `OPENAI_BASE_URL` at the service.

**Model-name prefix routing:** If a model name starts with `openai/`, `gpt-`, `qwen/`, or `qwen-`, the provider is selected by the prefix regardless of which env vars are set. This prevents accidental misrouting to Anthropic when multiple credentials exist in the environment.

### Tested models and aliases

These are the models registered in the built-in alias table with known token limits:

| Alias | Resolved model name | Provider | Max output tokens | Context window |
|---|---|---|---|---|
| `opus` | `claude-opus-4-6` | Anthropic | 32 000 | 200 000 |
| `sonnet` | `claude-sonnet-4-6` | Anthropic | 64 000 | 200 000 |
| `haiku` | `claude-haiku-4-5-20251213` | Anthropic | 64 000 | 200 000 |
| `grok` / `grok-3` | `grok-3` | xAI | 64 000 | 131 072 |
| `grok-mini` / `grok-3-mini` | `grok-3-mini` | xAI | 64 000 | 131 072 |
| `grok-2` | `grok-2` | xAI | — | — |

Any model name that does not match an alias is passed through verbatim. This is how you use OpenRouter model slugs (`openai/gpt-4.1-mini`), Ollama tags (`llama3.2`), or full Anthropic model IDs (`claude-sonnet-4-20250514`).

### User-defined aliases

You can add custom aliases in any settings file (`~/.config/cuicanai/settings.json`, `.claw/settings.json`, or `.claw/settings.local.json`):

```json
{
  "aliases": {
    "fast": "claude-haiku-4-5-20251213",
    "smart": "claude-opus-4-6",
    "cheap": "grok-3-mini"
  }
}
```

Local project settings override user-level settings. Aliases resolve through the built-in table, so `"fast": "haiku"` also works.

### How provider detection works

1. If the resolved model name starts with `claude` → Anthropic.
2. If it starts with `grok` → xAI.
3. Otherwise, `cuican` checks which credential is set: `ANTHROPIC_API_KEY`/`ANTHROPIC_AUTH_TOKEN` first, then `OPENAI_API_KEY`, then `XAI_API_KEY`.
4. If nothing matches, it defaults to Anthropic.

## FAQ

### What about Codex?

The name "codex" appears in the CuicanAI ecosystem but it does **not** refer to OpenAI Codex (the code-generation model). Here is what it means in this project:

- **`oh-my-codex` (OmX)** is the workflow and plugin layer that sits on top of `cuican`. It provides planning modes, parallel multi-agent execution, notification routing, and other automation features. See [PHILOSOPHY.md](./PHILOSOPHY.md) and the [oh-my-codex repo](https://github.com/Yeachan-Heo/oh-my-codex).
- **`.codex/` directories** (e.g. `.codex/skills`, `.codex/agents`, `.codex/commands`) are legacy lookup paths that `cuican` still scans alongside the primary `.claw/` directories.
- **`CODEX_HOME`** is an optional environment variable that points to a custom root for user-level skill and command lookups.

`cuican` does **not** support OpenAI Codex sessions, the Codex CLI, or Codex session import/export. If you need to use OpenAI models (like GPT-4.1), configure the OpenAI-compatible provider as shown above in the [OpenAI-compatible endpoint](#openai-compatible-endpoint) and [OpenRouter](#openrouter) sections.

## HTTP proxy support

`cuican` honours the standard `HTTP_PROXY`, `HTTPS_PROXY`, and `NO_PROXY` environment variables (both upper- and lower-case spellings are accepted) when issuing outbound requests to Anthropic, OpenAI-, and xAI-compatible endpoints. Set them before launching the CLI and the underlying `reqwest` client will be configured automatically.

### Environment variables

```bash
export HTTPS_PROXY="http://proxy.corp.example:3128"
export HTTP_PROXY="http://proxy.corp.example:3128"
export NO_PROXY="localhost,127.0.0.1,.corp.example"

cd rust
./target/debug/cuican prompt "hello via the corporate proxy"
```

### Programmatic `proxy_url` config option

As an alternative to per-scheme environment variables, the `ProxyConfig` type exposes a `proxy_url` field that acts as a single catch-all proxy for both HTTP and HTTPS traffic. When `proxy_url` is set it takes precedence over the separate `http_proxy` and `https_proxy` fields.

```rust
use api::{build_http_client_with, ProxyConfig};

// From a single unified URL (config file, CLI flag, etc.)
let config = ProxyConfig::from_proxy_url("http://proxy.corp.example:3128");
let client = build_http_client_with(&config).expect("proxy client");

// Or set the field directly alongside NO_PROXY
let config = ProxyConfig {
    proxy_url: Some("http://proxy.corp.example:3128".to_string()),
    no_proxy: Some("localhost,127.0.0.1".to_string()),
    ..ProxyConfig::default()
};
let client = build_http_client_with(&config).expect("proxy client");
```

### Notes

- When both `HTTPS_PROXY` and `HTTP_PROXY` are set, the secure proxy applies to `https://` URLs and the plain proxy applies to `http://` URLs.
- `proxy_url` is a unified alternative: when set, it applies to both `http://` and `https://` destinations, overriding the per-scheme fields.
- `NO_PROXY` accepts a comma-separated list of host suffixes (for example `.corp.example`) and IP literals.
- Empty values are treated as unset, so leaving `HTTPS_PROXY=""` in your shell will not enable a proxy.
- If a proxy URL cannot be parsed, `cuican` falls back to a direct (no-proxy) client so existing workflows keep working; double-check the URL if you expected the request to be tunnelled.

## Common operational commands

```bash
cd rust
./target/debug/cuican status
./target/debug/cuican sandbox
./target/debug/cuican agents
./target/debug/cuican mcp
./target/debug/cuican skills
./target/debug/cuican system-prompt --cwd .. --date 2026-04-04
```

## Session management

REPL turns are persisted under `.claw/sessions/` in the current workspace.

```bash
cd rust
./target/debug/cuican --resume latest
./target/debug/cuican --resume latest /status /diff
```

Useful interactive commands include `/help`, `/status`, `/cost`, `/config`, `/session`, `/model`, `/permissions`, and `/export`.

## Config file resolution order

Runtime config is loaded in this order, with later entries overriding earlier ones:

1. `~/.claw.json`
2. `~/.config/cuicanai/settings.json`
3. `<repo>/.claw.json`
4. `<repo>/.claw/settings.json`
5. `<repo>/.claw/settings.local.json`

## Mock parity harness

The workspace includes a deterministic Anthropic-compatible mock service and parity harness.

```bash
cd rust
./scripts/run_mock_parity_harness.sh
```

Manual mock service startup:

```bash
cd rust
cargo run -p mock-anthropic-service -- --bind 127.0.0.1:0
```

## Verification

```bash
cd rust
cargo test --workspace
```

## Business-understanding readiness

To operationalize a business-aware agent safely, copy the templates and run the readiness check:

```bash
mkdir -p .claw/business
cp .claw/business/*.example.json .claw/business/
mv .claw/business/context.manifest.example.json .claw/business/context.manifest.json
mv .claw/business/kpi.catalog.example.json .claw/business/kpi.catalog.json
mv .claw/business/governance.example.json .claw/business/governance.json
./scripts/business-readiness-check.py --root .
```

See:

- [`docs/business-agent-roadmap.md`](./docs/business-agent-roadmap.md)
- [`docs/business-governance-checklist.md`](./docs/business-governance-checklist.md)

## Intent OS Gate-A (week 1)

Run the week-1 governance and contract gate:

```bash
./scripts/intent-gate-check.py --root .
```

Primary artifacts:

- [`.claw/intent-os/intent.schema.json`](./.claw/intent-os/intent.schema.json)
- [`.claw/intent-os/action-plan.schema.json`](./.claw/intent-os/action-plan.schema.json)
- [`.claw/intent-os/policy.risk-matrix.json`](./.claw/intent-os/policy.risk-matrix.json)
- [`.claw/intent-os/week1.tasks.json`](./.claw/intent-os/week1.tasks.json)
- [`docs/intent-os-week1-plan.md`](./docs/intent-os-week1-plan.md)
- [`docs/intent-os-week1-review.md`](./docs/intent-os-week1-review.md)

## Intent OS Gate-B (week 2 skeleton)

Run week-2 skeleton checks:

```bash
cargo test --manifest-path rust/Cargo.toml -p runtime intent_os
./scripts/intent-gate-b-check.py --root .
```

Week-2 artifacts:

- [`.claw/intent-os/provider.contract.json`](./.claw/intent-os/provider.contract.json)
- [`.claw/intent-os/week2.tasks.json`](./.claw/intent-os/week2.tasks.json)
- [`rust/crates/runtime/src/intent_os.rs`](./rust/crates/runtime/src/intent_os.rs)
- [`docs/intent-os-week2-plan.md`](./docs/intent-os-week2-plan.md)
- [`docs/intent-os-week2-review.md`](./docs/intent-os-week2-review.md)

## Intent OS Gate-C precheck (week 3)

Run week-3 observability checks:

```bash
cargo test --manifest-path rust/Cargo.toml -p runtime intent_os
./scripts/intent-gate-c-precheck.py --root .
```

Week-3 artifacts:

- [`.claw/intent-os/week3.tasks.json`](./.claw/intent-os/week3.tasks.json)
- [`scripts/intent-gate-c-precheck.py`](./scripts/intent-gate-c-precheck.py)
- [`docs/intent-os-week3-plan.md`](./docs/intent-os-week3-plan.md)
- [`docs/intent-os-week3-review.md`](./docs/intent-os-week3-review.md)

## Intent OS Gate-C formal (week 4 rollback)

Run week-4 rollback and Gate-C formal checks:

```bash
cargo test --manifest-path rust/Cargo.toml -p runtime intent_os
./scripts/intent-gate-c-check.py --root .
```

Week-4 artifacts:

- [`.claw/intent-os/week4.tasks.json`](./.claw/intent-os/week4.tasks.json)
- [`docs/intent-os-week4-rollback-drills.md`](./docs/intent-os-week4-rollback-drills.md)
- [`docs/intent-os-week4-plan.md`](./docs/intent-os-week4-plan.md)
- [`docs/intent-os-week4-review.md`](./docs/intent-os-week4-review.md)
- [`scripts/intent-gate-c-check.py`](./scripts/intent-gate-c-check.py)

## Intent OS Week 5 eval loop

Run weekly evaluation and Gate-D precheck:

```bash
./scripts/intent-weekly-eval.py --root .
./scripts/intent-gate-d-precheck.py --root .
```

Week-5 artifacts:

- [`.claw/intent-os/eval-cases.week5.json`](./.claw/intent-os/eval-cases.week5.json)
- [`.claw/intent-os/week5.tasks.json`](./.claw/intent-os/week5.tasks.json)
- [`scripts/intent-weekly-eval.py`](./scripts/intent-weekly-eval.py)
- [`scripts/intent-gate-d-precheck.py`](./scripts/intent-gate-d-precheck.py)
- [`docs/intent-os-week5-plan.md`](./docs/intent-os-week5-plan.md)
- [`docs/intent-os-week5-review.md`](./docs/intent-os-week5-review.md)

## Intent OS Week 6 portability + trend checks

Run Week 6 checks:

```bash
./scripts/intent-weekly-eval.py --root .
./scripts/intent-provider-consistency.py --root .
./scripts/intent-gate-d-check.py --root .
```

Week-6 artifacts:

- [`.claw/intent-os/week6.tasks.json`](./.claw/intent-os/week6.tasks.json)
- [`scripts/intent-provider-consistency.py`](./scripts/intent-provider-consistency.py)
- [`scripts/intent-gate-d-check.py`](./scripts/intent-gate-d-check.py)
- [`docs/intent-os-week6-plan.md`](./docs/intent-os-week6-plan.md)
- [`docs/intent-os-week6-review.md`](./docs/intent-os-week6-review.md)

## Intent OS Week 7 growth surface

Run week7 business-surface checks:

```bash
./scripts/intent-growth-dashboard.py --root .
./scripts/intent-top3-actions.py --root .
./scripts/intent-gate-e-check.py --root .
```

Week-7 artifacts:

- [`.claw/intent-os/growth-leads.sample.json`](./.claw/intent-os/growth-leads.sample.json)
- [`.claw/intent-os/week7.tasks.json`](./.claw/intent-os/week7.tasks.json)
- [`scripts/intent-growth-dashboard.py`](./scripts/intent-growth-dashboard.py)
- [`scripts/intent-top3-actions.py`](./scripts/intent-top3-actions.py)
- [`scripts/intent-gate-e-check.py`](./scripts/intent-gate-e-check.py)
- [`docs/intent-os-week7-plan.md`](./docs/intent-os-week7-plan.md)
- [`docs/intent-os-week7-review.md`](./docs/intent-os-week7-review.md)

## Intent OS Week 8 release hardening

Run release-hardening sequence (release checker also runs the **full Gate A–E suite** and **JSON Schema** validation on fixtures):

```bash
./scripts/intent-all-gates.py --root .
./scripts/intent-schema-validate.py --root .
./scripts/intent-weekly-eval.py --root .
./scripts/intent-provider-consistency.py --root .
./scripts/intent-growth-dashboard.py --root .
./scripts/intent-top3-actions.py --root .
./scripts/intent-release-check.py --root .
```

Use `./scripts/intent-release-check.py --root . --skip-gate-suite` only if you intentionally want artifact checks **without** re-running subprocess gates (local debugging).

Week-8 artifacts:

- [`.claw/intent-os/week8.tasks.json`](./.claw/intent-os/week8.tasks.json)
- [`scripts/intent-all-gates.py`](./scripts/intent-all-gates.py)
- [`scripts/intent-schema-validate.py`](./scripts/intent-schema-validate.py)
- [`scripts/intent-release-check.py`](./scripts/intent-release-check.py)
- [`.claw/intent-os/samples/`](./.claw/intent-os/samples/) (schema fixtures validated in CI)
- [`docs/intent-os-pilot-checklist.md`](./docs/intent-os-pilot-checklist.md)
- [`docs/intent-os-rollback-runbook.md`](./docs/intent-os-rollback-runbook.md)
- [`docs/intent-os-pilot-day1-day7.md`](./docs/intent-os-pilot-day1-day7.md)
- [`docs/intent-os-pilot-daily-report-template.md`](./docs/intent-os-pilot-daily-report-template.md)
- [`docs/intent-os-pilot-weekly-review-template.md`](./docs/intent-os-pilot-weekly-review-template.md)
- [`docs/intent-os-week8-plan.md`](./docs/intent-os-week8-plan.md)
- [`docs/intent-os-week8-review.md`](./docs/intent-os-week8-review.md)

## Intent OS in `cuican` CLI and Cuican Hub

### CLI subcommands (no `config.toml` required)

```bash
cuican intent-os run --goal "Describe the rollout" --risk-tier auto
cuican intent-os rollback --journal-json '{"action_id":"…","plan_id":"…",…}' --execute
```

### LLM turn gating (`cuican` prompt / REPL)

- **`--intent-os`** — run the Intent OS policy skeleton **before** each provider call.
- **`--intent-os-risk-tier`** — floor tier (`auto` \| `human_required` \| `never_auto`). If you pass **`--intent-os` without** this flag, the CLI **infers** stricter tiers from goal text (e.g. invoice/payment wording) and takes the **stricter** of floor vs inferred.
- **`--intent-os-intent-id`** — optional fixed `intent_id` for all gated turns in the process.
- **`--intent-os-approve`** — for `human_required`, skip the interactive “Proceed?” prompt after out-of-band human sign-off (for CI/scripts).

**Audit journal:** each gated evaluation appends one JSON line to **`<session-file-stem>.intent-os.journal.jsonl`** in the same directory as the active session (e.g. next to `.config/cuicanai/sessions/<id>.jsonl`).

### Cuican Hub desktop

The Hub UI includes an **Intent OS** section that invokes Tauri commands `intent_os_run_turn` and `intent_os_rollback_turn`, using the same **`runtime::intent_os`** implementation as the CLI (`provider_slug_for_model` aligns with `cuican` provider labels).

## Cuican Hub (optional desktop + REST)

The **`cuican-hub/`** Tauri app stores local profiles, pairing, tasks, and protocol drafts, and serves a small REST API on **`127.0.0.1`** (default port **18765**) for the `cuican` CLI (`/hub sync`, `/task new`, etc.).

**Develop the UI + native shell** (from repo root):

```bash
cd cuican-hub
npm install
npm run tauri -- dev
```

`package.json` exposes the script name **`tauri`** only; use **`--`** so npm forwards **`dev`** to the Tauri CLI (same pattern as `npm run tauri -- build`). Full env vars, mock integration tests, and packaging notes live in [`cuican-hub/README.md`](./cuican-hub/README.md).

**CLI integration:** export **`CUICAN_HUB_USER_ID`** (must match the user id you use inside Hub). Optionally set **`CUICAN_HUB_API_BASE`** if Hub listens somewhere other than the default. Run **`/hub sync`** inside `cuican` to verify connectivity.

### Requirement clarification — conflict detection（需求澄清 · 冲突检测）

After **`/clarify ask`** produces questions and you answer with **`/clarify finalize <clarify_session_id> '<answers-json>'`**, the Hub calls DeepSeek again to **scan the structured requirement for contradictions** (for example tight budget vs very large scope). The API response includes a **`conflicts`** string array.

- **If there are warnings:** the CLI prints a **yellow highlighted** list and asks whether to continue (**`y`** / **`n`**). Choosing **`n`** cancels printing the full result so you can adjust answers and re-run finalize.
- **If the model returns no issues or the call fails:** `conflicts` is empty and the flow continues without blocking (fail-open so Hub stays usable offline).

REST equivalent: `POST /api/task/clarify/finalize` — same `conflicts` field.

### Task decomposition — dependency inference（任务拆解 · 依赖推理）

**`/task new`** and **`/task propose`** send the intent to Hub **`POST /api/task/parse`**. After tasks are generated, the backend **infers prerequisite dependencies** (logical task ids) and attaches a **`depends_on`** array on each task. The response also includes **`mermaid_flowchart`**: nodes are linked with **`-->`** edges when dependencies exist (with optional styling for dependent nodes).

- **`/task propose`** prints each line as **`[index] (id) title [依赖: t1, …]`** when dependencies exist, and offers a menu item to **re-print the Mermaid diagram** before you confirm publish.
- On **publish**, prerequisite links are stored in the **`tasks.dependencies`** column (JSON array of prerequisite **row ids** in the same session).

Optional: **`POST /api/task/session/:id/depends`** (and CLI menu **4** in propose) let you **override `depends_on`** before publishing without re-calling the LLM.

## Workspace overview

Current Rust crates:

- `api`
- `commands`
- `compat-harness`
- `mock-anthropic-service`
- `plugins`
- `runtime`
- `rusty-claude-cli`
- `telemetry`
- `tools`
