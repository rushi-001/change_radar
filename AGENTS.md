# AGENTS.md

## What exists today
- Early scaffold only: React `greet` template + Tauri v2 shell. README documents the v1 product spec/roadmap, but git/index/detector/graph code is not implemented yet — trust code and config over README for current state.
- Flat root layout: frontend files (`index.html`, `src/`, `vite.config.ts`, `tsconfig*.json`, `package.json`, `package-lock.json`) live at the repo root; Rust lives in the single crate `src-tauri/`. There is no root `Cargo.toml` or Cargo workspace yet.

## Commands
- From the repo root: `npm install`, `npm run dev` (Vite only), `npm run build`, `npm run preview`, `npm run tauri dev`, `npm run tauri build`.
- `npm run build` is `tsc && vite build`: typecheck runs first, and `tsconfig.json` enables `strict`, `noUnusedLocals`, `noUnusedParameters`, so unused code fails the build.
- `npm run tauri dev` runs `npm run dev` as its `beforeDevCommand` and expects Vite on http://localhost:1420 (strict port). Needs stable Rust and Tauri v2 system dependencies (README).
- Rust checks: `cargo check` / `cargo test` from `src-tauri/`; artifacts go to `src-tauri/target/`.
- No test runner, lint/format config, CI workflows, or task runner exist yet — don't assume those commands exist.

## Tauri wiring gotchas
- Keep `src-tauri/` next to the root `package.json`; the Tauri CLI resolves the Rust project from there. `frontendDist: "../dist"` in `src-tauri/tauri.conf.json` is relative to that config file — it points to root `dist/`. Update it if the layout changes.
- `src-tauri/icons/` is empty even though `tauri.conf.json` lists five icons — add real icons before `npm run tauri build` can bundle.
- Keep the `windows_subsystem` cfg attribute in `src-tauri/src/main.rs` (the source comment says DO NOT REMOVE).
- `src-tauri/gen/schemas` is generated and gitignored; `capabilities/default.json` references the generated desktop schema.
- Template name `tauri-app` is repeated in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, and `tauri.conf.json`; a rename must update all of them.
