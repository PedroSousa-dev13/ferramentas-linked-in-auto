#!/usr/bin/env bash
# Worktree setup — linkedin-auto-apply. Prepares a fresh git worktree for
# autonomous agents. Idempotent: safe to run every time a worktree is created.
# Stack: Rust core (app/linkedin-auto-apply) + Tauri 2/React UI (app/desktop-v2, Bun).
set -euo pipefail

CURRENT_ROOT="$(pwd)"
# First line of `git worktree list --porcelain` is the main worktree.
MAIN_ROOT="$(git worktree list --porcelain | awk '/^worktree /{print $2; exit}')"

echo "==> Worktree setup: $CURRENT_ROOT"
echo "    main worktree: $MAIN_ROOT"

# 1) Copy env files from the main worktree when missing here (never overwrite).
#    The repo has no .env files; runtime user data lives in
#    %LOCALAPPDATA%\LinkedInAutoApply (shared across worktrees).
for f in .env .env.local; do
  if [ -f "$MAIN_ROOT/$f" ] && [ ! -f "$CURRENT_ROOT/$f" ]; then
    cp "$MAIN_ROOT/$f" "$CURRENT_ROOT/$f"
    echo "    copied $f from main worktree"
  fi
done

# 2) Frontend deps (Bun, frozen lockfile) in app/desktop-v2.
if [ -f app/desktop-v2/bun.lock ]; then
  (cd app/desktop-v2 && bun install --frozen-lockfile)
fi

# 3) Prefetch Rust deps for both crates (core + Tauri shell).
if [ -f app/linkedin-auto-apply/Cargo.toml ]; then
  (cd app/linkedin-auto-apply && cargo fetch)
fi
if [ -f app/desktop-v2/src-tauri/Cargo.toml ]; then
  (cd app/desktop-v2/src-tauri && cargo fetch)
fi

echo "==> Worktree Ready"
echo "    root:   $CURRENT_ROOT"
echo "    branch: $(git branch --show-current)"