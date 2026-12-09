# AGENTS.md

## What exists today
- Early scaffold: React `greet` template + Tauri v2 shell. README documents the v1 product spec/roadmap, but git/index/detector/graph features are not implemented yet — trust code and config over README for current state.
- Flat root layout: frontend files (`index.html`, `src/`, `vite.config.ts`, `tsconfig*.json`, `package.json`, `package-lock.json`) live at the repo root; Rust is a workspace rooted at `/Cargo.toml`.
- Workspace members: `src-tauri` (package `tauri-app`, the desktop shell) and four library stubs in `crates/` — `change-radar-core`, `change-radar-git`, `change-radar-index`, `change-radar-detectors`. The app depends on `change-radar-core` via a path dependency and calls `change_radar_core::APP_NAME`.

## Commands
- From the repo root: `npm install`, `npm run dev` (Vite only), `npm run build`, `npm run preview`, `npm run tauri dev`, `npm run tauri build`.
- `npm run build` is `tsc && vite build`: typecheck runs first, and `tsconfig.json` enables `strict`, `noUnusedLocals`, `noUnusedParameters`, so unused code fails the build.
- `npm run tauri dev` runs `npm run dev` as its `beforeDevCommand` and expects Vite on http://localhost:1420 (strict port). Needs stable Rust and Tauri v2 system dependencies (README).
- Rust: run `cargo build` / `cargo test --workspace` from the repo root (builds every member). Focus one crate with `-p`, e.g. `cargo check -p change-radar-core`. Artifacts go to root `target/`; commit `Cargo.lock`.
- No test runner, lint/format config, CI workflows, or task runner exist yet — don't assume those commands exist.

## Tauri wiring gotchas
- Keep `src-tauri/` next to the root `package.json`; the Tauri CLI resolves the Rust project from there. `frontendDist: "../dist"` in `src-tauri/tauri.conf.json` is relative to that config file — it points to root `dist/`. Update it if the layout changes.
- `tauri.conf.json` uses the logo PNGs in `src/assets/` (`../src/assets/logo-*.png`) as app icons. `tauri::generate_context!` requires at least one PNG at compile time; Windows/macOS bundling still needs `.ico`/`.icns` (generate with `npm run tauri icon src/assets/logo-1024x1024.png`).
- Keep the `windows_subsystem` cfg attribute in `src-tauri/src/main.rs` (the source comment says DO NOT REMOVE).
- `src-tauri/gen/schemas` is generated and gitignored; `capabilities/default.json` references the generated desktop schema.
- Naming is split: `package.json`/`package-lock.json`/`src-tauri/Cargo.toml` still use `tauri-app`; `productName`/window title are "Changes Radar". Renames must update all of these.
- On this machine (Hyprland + NVIDIA), `tauri dev` can die with `Gdk-Message: Error 71` — run with `WEBKIT_DISABLE_DMABUF_RENDERER=1` or `GDK_BACKEND=x11`. This is a runtime graphics issue, not a build error.
