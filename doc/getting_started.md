# Getting started

There is no release yet. The project is an early scaffold: the GPUI desktop shell opens, but the analysis features (Git/index/detectors/graph) are not implemented yet.

## Prerequisites

- [Rust](https://rustup.rs/) (stable toolchain)
- Git
- A working desktop session for GPUI (Wayland or X11 on Linux; macOS/Windows are supported by GPUI)

## Build and run

From the repo root:

```bash
git clone https://github.com/rushi-001/change_radar.git
cd changes_radar

cargo build
cargo run-dev
```

`cargo build` builds all default workspace members; `cargo run-dev` runs the app with the dev profile. You should see a desktop window with the message `Hello from Change Radar (GPUI)`. This confirms the GPUI shell is running. Dev builds also print lifecycle logs with IST timestamps and colored level labels to stderr; release builds print no logs.

## Tests and focused checks

```bash
cargo test-all

cargo check-app
cargo test -p change-radar-core
```

For named shortcuts and dev/release profile selection, see [Commands and profiles](commands.md).

## What works right now

- `crates/app` (`change-radar-app`): GPUI desktop shell that opens a hello window.
- `crates/core`, `crates/git`, `crates/index`, `crates/detectors`: Rust library crates (scaffolds/placeholders for the planned engine).

See [Architecture](architecture.md) for crate boundaries and [Roadmap](roadmap.md) for planned work.

## Notes

- Build artifacts are written to `target/` at the repo root.
- The previous Tauri/React web code/config has been removed; logo assets were moved to `public/assets/`. The GPUI desktop app in `crates/app` is the active UI.
- Platform support is decoupled in `crates/app/Cargo.toml`: Wayland/X11 features are enabled only for Linux/FreeBSD; Windows and macOS use GPUI's native platform crates with no extra features. See [Platform support](platform_support.md).
- Commands may change as the project evolves, but the commands above match the current workspace setup.
