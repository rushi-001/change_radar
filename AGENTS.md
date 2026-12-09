# AGENTS.md

## What exists today
- Early scaffold: React + Tauri v2 shell (template remnants remain). README is a v1 spec/roadmap; git/index/detector/graph features are not implemented yet — trust code/config over README for current state.
- Flat root layout: frontend files (`index.html`, `src/`, `vite.config.ts`, `tsconfig*.json`, `package.json`, `package-lock.json`) live at repo root; Rust is a workspace rooted at `/Cargo.toml`.
- Workspace members: `src-tauri` (package `tauri-app`, desktop shell) and four library crates in `crates/` — `change-radar-core`, `change-radar-git`, `change-radar-index`, `change-radar-detectors`. Only `change-radar-core` is wired into the app today (`src-tauri` path-depends on it; other crates are stubs).

## Commands
- From repo root: `npm install`, `npm run dev` (Vite only), `npm run build`, `npm run preview`, `npm run tauri dev`, `npm run tauri build`.
- `npm run build` is `tsc && vite build` (typecheck first). `tsconfig.json` is strict and enables `noUnusedLocals`/`noUnusedParameters`, so unused code fails the build. `tsconfig.node.json` covers `vite.config.ts`.
- `npm run tauri dev` runs `npm run dev` as `beforeDevCommand` and expects Vite on http://localhost:1420 (strict port). Needs stable Rust + Tauri v2 system dependencies.
- Rust: `cargo build` / `cargo test --workspace` from repo root (all members). Focus one crate with `-p`, e.g. `cargo check -p change-radar-core` or `cargo test -p change-radar-core`. Artifacts go to root `target/`; commit `Cargo.lock`.
- No test runner, lint/format config, CI workflows, or task runner exist yet — don't assume those commands exist.

## Wiring / gotchas
- Frontend↔Rust: Tauri commands are defined/registered in `src-tauri/src/lib.rs` via `#[tauri::command]` + `tauri::generate_handler![]`; the frontend invokes them with `@tauri-apps/api` (`invoke`).
- Keep `src-tauri/` next to root `package.json`; the Tauri CLI resolves the Rust project from there. `frontendDist: "../dist"` in `src-tauri/tauri.conf.json` is relative to that config file (points to root `dist/`).
- `tauri.conf.json` uses logo PNGs in `src/assets/` (`../src/assets/logo-*.png`) as app icons. `tauri::generate_context!` needs at least one PNG at compile time; Windows/macOS bundling still needs `.ico`/`.icns` (`npm run tauri icon src/assets/logo-1024x1024.png`).
- Keep the `windows_subsystem` cfg attribute in `src-tauri/src/main.rs` (comment: DO NOT REMOVE). `src-tauri/gen/schemas` is generated and gitignored; `capabilities/default.json` references the generated desktop schema.
- Naming is split: `package.json`/`package-lock.json`/`src-tauri/Cargo.toml` still use `tauri-app`; `productName`/window title are "Changes Radar". Renames must update all of these.
- `vite.config.ts` reads `TAURI_DEV_HOST` via `node:process` (with a `@ts-expect-error` because `@types/node` is not installed) — keep that in mind when editing config.
- On this machine (Hyprland + NVIDIA), `tauri dev` can fail with `Gdk-Message: Error 71` — run with `WEBKIT_DISABLE_DMABUF_RENDERER=1` or `GDK_BACKEND=x11` (runtime graphics issue, not a build error).
