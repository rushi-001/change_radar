# Architecture

## What exists today

- Early scaffold. `README.md` is the v1 spec/roadmap; the only working feature is the GPUI desktop shell — trust code/config over this document for current implementation state.
- Cargo workspace: root `Cargo.toml`, `resolver = "2"`, all crates on Rust `edition = "2024"`. Members are `crates/*`, and `default-members` lists all five, so plain `cargo` commands cover them all.
- Legacy Tauri/React code/config has been removed; logo assets live in `public/assets/` and screenshots/logo in `public/` (all tracked). The GPUI app in `crates/app` is the active UI.

## Workspace layout

```text
change_radar/
├── .cargo/config.toml       # Cargo aliases (see commands.md)
├── crates/
│   ├── app/                 # change-radar-app: GPUI desktop binary
│   ├── core/                # change-radar-core: shared constants/types
│   ├── git/                 # change-radar-git: Git/history placeholder
│   ├── index/               # change-radar-index: parsing/graph placeholder
│   └── detectors/           # change-radar-detectors: rules placeholder
├── doc/                     # topic-based documentation
├── public/                  # logo, screenshots, and logo assets
├── Cargo.toml
└── Cargo.lock
```

## Crates

| Crate | Path | State |
| --- | --- | --- |
| `change-radar-app` | `crates/app` | GPUI desktop binary; only real implementation |
| `change-radar-core` | `crates/core` | Stub with `add` + dummy test and `APP_NAME` |
| `change-radar-git` | `crates/git` | Stub with `add` + dummy test |
| `change-radar-index` | `crates/index` | Stub with `add` + dummy test |
| `change-radar-detectors` | `crates/detectors` | Stub with `add` + dummy test |

`crates/*` library crates are plain Rust with no GPUI dependency. Keep UI/app-specific code in `crates/app`; shared engine types belong in library crates.

## GPUI shell pattern

`crates/app/src/main.rs`:

- Dependencies: `gpui = "0.3"`, `gpui-component = "1.0"`, `gpui_platform = "0.3"`, `time = "0.3"`.
- Use `gpui_platform::application().run(|cx: &mut App| ...)`; gpui 0.3 has no `Application::new()`.
- Call `gpui_component::init(cx)` before opening windows.
- Make the window root with `cx.new(|cx| Root::new(view, window, cx))`, where `view = cx.new(...)` implements `Render`.
- Logging lives in `crates/app/src/logger.rs`. `logger::default_logger()` injects `IstClock` (IST timestamps via `time`) and a writer (`StderrLogWriter` in dev, `NoopLogWriter` in release). Call `error`, `warn`, `info`, `debug`, or `trace` with `format_args!`; dev logs use ANSI-colored level labels, and release builds print nothing.

Platform-specific dependency wiring is in [Platform support](platform_support.md).

## Tech stack

| Layer | Technology (target) |
| --- | --- |
| Desktop shell | GPUI (Rust) |
| Core engine | Rust |
| Parsing | Tree-sitter |
| Import resolution | `oxc_resolver` |
| Git and history | `git2` (libgit2) |
| Live graph | `petgraph` |
| Persistence | SQLite (`rusqlite`, WAL mode) |
| File watching | `notify` + `ignore` |
| UI | GPUI |

Only the Rust/GPUI rows exist today; the rest are planned.

## Naming

Product name is "Changes Radar" (`crates/core/src/lib.rs` `APP_NAME`), though the window title and README use "Change Radar". Keep naming consistent with surrounding text.
