# AGENTS.md

## What exists today
- Early scaffold: Rust workspace with library crates; the desktop shell is being migrated to GPUI (Tauri has been removed). README is a v1 spec/roadmap; git/index/detector/graph features are not implemented yet — trust code/config over README for current state.
- Flat root layout: Rust workspace rooted at `/Cargo.toml`. Legacy frontend files (`index.html`, `src/`, `vite.config.ts`, `tsconfig*.json`, `package.json`, `package-lock.json`) remain from the previous Tauri/React shell and may be removed or repurposed as the GPUI shell is added.
- Workspace members: four library crates in `crates/` — `change-radar-core`, `change-radar-git`, `change-radar-index`, `change-radar-detectors`. No desktop app crate is wired in yet.

## Commands
- Rust: `cargo build` / `cargo test --workspace` from repo root (all members). Focus one crate with `-p`, e.g. `cargo check -p change-radar-core` or `cargo test -p change-radar-core`. Artifacts go to root `target/`; commit `Cargo.lock`.
- No test runner, lint/format config, CI workflows, or task runner exist yet — don't assume those commands exist.

## Wiring / gotchas
- `crates/*` are plain Rust libraries. The GPUI desktop app crate is not added yet.
- Naming: product name is "Changes Radar" / "Change Radar" (see `crates/core` `APP_NAME` and README). Keep naming consistent when adding new crates.
- When adding the GPUI shell, prefer a new workspace member crate (e.g. `crates/app` or `app/`) rather than reviving the old `src-tauri` layout.
