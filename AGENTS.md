# linkedin-auto-apply — Agent Instructions

<!-- Source of truth for all CLI agents. CLAUDE.md and .cursorrules are symlinks
     (or synced copies on Windows) to this file. Keep them in sync. -->

## Project Overview & Tech Stack

- Desktop app for LinkedIn **Easy Apply** automation: drives a real Chrome-family
  browser over CDP (Chrome DevTools Protocol); Tauri 2 + React UI on a Rust
  automation core.
- Core: Rust stable (edition 2021), library crate only — chromiumoxide, tokio,
  anyhow, serde. No binary, no UI.
- UI: `app/desktop-v2` — Tauri 2 shell (Rust) + React 19 + Vite 8 + Tailwind 4 +
  TypeScript (strict). Package manager: **Bun** (`bun.lock`); Tauri CLI via
  `bun run tauri`.
- No database. User data is JSON/CSV under `%LOCALAPPDATA%\LinkedInAutoApply`
  (override env: `LAA_DATA_DIR`). No `.env` files; safe examples:
  `app/linkedin-auto-apply/config.example.json`, `profile.example.json`.

## Exact Commands (verified)

```sh
# install frontend deps (Bun, frozen lockfile — use this in worktrees)
cd app/desktop-v2 && bun install --frozen-lockfile

# prefetch Rust deps (both crates)
cd app/linkedin-auto-apply && cargo fetch
cd app/desktop-v2/src-tauri && cargo fetch

# dev (opens the app window with HMR)
cd app/desktop-v2 && bun run tauri dev

# build
cd app/desktop-v2 && bun run build          # frontend only (dist/)
cd app/desktop-v2 && bun run tauri build    # NSIS installer
cd app/linkedin-auto-apply && cargo build --release

# typecheck (frontend)
cd app/desktop-v2 && bun run typecheck      # tsc --noEmit

# lint — none configured (no ESLint or clippy config in the repo)

# full test run (core: 89 tests — unit + integration)
cd app/linkedin-auto-apply && cargo test

# single test
cd app/linkedin-auto-apply && cargo test <test_name>

# frontend QA in a plain browser (dev-only mock state, no Tauri shell)
cd app/desktop-v2 && bun run dev
```

CI mirrors this on Windows (`.github/workflows/ci.yml`): core → `cargo test` +
`cargo build --release`; v2 → `bun install`, `bun run typecheck`,
`bun run build`, `bun run tauri build`. Release on `v*` tags (`release.yml`).

## Architecture & Code Conventions

- `app/linkedin-auto-apply/` — automation core (library, UI-independent):
  `browser.rs` (browser detection/launch over CDP, job object — no orphans),
  `linkedin.rs` (job listings, forms, answers, pacing), `search.rs` (search URL
  building), `queue.rs` (queue model, daily limit, pacing validation),
  `runner.rs` (run orchestration start/pause/stop), `events.rs` (`UiEvent`
  runner→UI channel), `config/profile/pending/persist/paths/logging` (data
  layer, atomic writes), `validation/templates/countries/i18n` (support).
  Tests: in-module `#[cfg(test)]` + `tests/core.rs`.
- `app/desktop-v2/src-tauri/` — Tauri shell: `src/commands/` (meta, profile,
  queue, run), `events.rs` (emit bridge), `state.rs` (`AppState` behind a
  Mutex). Path dependency on the core with `default-features = false`.
- `app/desktop-v2/src/` — React frontend: `app/` feature views, `components/`
  primitives, `lib/` pure utils (`tauri.ts` invoke bridge, `mock.ts` dev-only
  state), `styleguide/tokens.ts` design tokens. Tailwind 4 `@theme` tokens live
  in `styles.css` — source of truth.
- `mockups/` — static HTML mockups, reference only.
- Naming: Rust `snake_case`; TS components PascalCase. Module-level `//!` doc
  comments; existing comments are in Portuguese — match the surrounding language.
- Errors: Rust `anyhow::Result` + `.context(...)`; frontend strict TS
  (`strict`, `noUnusedLocals`, `noUnusedParameters`) — no `any`, no silent
  casts; types live with the module that owns them.
- Clean architecture: the core stays UI-independent; the UI talks to the core
  only through Tauri commands/events. No shortcuts that pollute the structure.

## Autonomous Execution Rules (CRITICAL)

1. **Plan First:** any task touching >2 files gets a step-by-step plan in
   `.agent/PLAN.md` before code is modified.
2. **Atomic Changes:** small, modular, focused edits. Targeted diffs over whole
   file rewrites.
3. **Zero-Trust Verification Loop:** after every code change run the
   typechecker and relevant tests above (frontend: `bun run typecheck`; core:
   `cargo test`). Fix all errors before finishing. Never declare a task "done"
   without passing verification.
4. **Context Hygiene:** before ending a session, update `.agent/STATE.md` with
   completed work, architectural decisions and pending steps.
5. **Safety Guardrails:** never commit secrets; never put real credentials in
   tracked files. Never run destructive commands (`rm -rf`, `git reset --hard`,
   `git push --force`, deleting user data) without explicit owner approval.
   Never kill processes by image name — find the concrete PID by port
   (`netstat -ano | findstr :<port>`) and kill only that PID; the app's browser
   is launched with `--remote-debugging-port=0` (random port), so identify the
   actual port first. Keep `dry_run = true` until the flow is validated
   manually; automation ceiling 10–20 applications/day (LinkedIn ToS risk).

## Worktree Setup

New worktree: run `bash scripts/worktree-setup.sh` (copies env files from the
main worktree, installs deps with frozen lockfile, prefetches Rust deps). It is
idempotent.

## Project-Specific Notes

- Default branch: `main`. Remotes: `origin` (GitHub — PRs and CI) and `gitlab`
  (mirror). Releases are tagged `v*` and must match the `app/desktop-v2`
  version.
- The legacy egui UI (v0.1.x) was removed on 2026-12-17 — do not resurrect it.
- Runtime data (`config.json`, `profile.json`, `pending_questions.json`,
  `applied.csv`, `chrome-profile/`, `debug/`) is gitignored — never commit it.