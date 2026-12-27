# AGENTS.md

## What exists today
- Early scaffold. `README.md` is the v1 spec/roadmap; trust code/config over docs for current state.
- Cargo workspace (`resolver = "2"`, Rust edition 2024). Members are `crates/*`; `default-members` lists all five.
- `change-radar-app` (`crates/app`, GPUI desktop binary) is the active UI. `crates/app/src/main.rs` creates a flume channel, spawns an async subscriber task, publishes one sample `IndexProgress` event, and updates `RadarView` holding `AppState`.
- `change-radar-core` (`crates/core`) owns the engine/UI boundary: `EngineEvent` in `event.rs`, the `AppState::apply` reducer in `state.rs`, and the flume-backed `event_channel()` / `EventPublisher` / `EventSubscriber` in `channel.rs`, re-exported from `lib.rs`. Engine crates publish events; core has no GPUI dependency.
- `change-radar-git`, `change-radar-index`, `change-radar-detectors` remain stubs (`add` + dummy test). There is no engine code yet.
- Legacy Tauri/React code/config has been removed; logo assets live in `public/assets/` and screenshots/logo in `public/` (tracked). Topic docs live in `doc/` (index at `doc/README.md`) and are partly stale.

## Commands
- Cargo aliases in `.cargo/config.toml`: `cargo build-dev`, `cargo run-dev`, `cargo build-prod`, `cargo run-prod`, `cargo check-app`, `cargo test-all`.
- Use `cargo check-app` or `cargo run-dev` to verify GPUI app changes. `cargo test-all` / `cargo test --workspace` runs only core state/event/channel tests plus the stubs' `add` tests; the app has no tests.
- Run `./scripts/check.sh` before committing. It runs in order: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Fix formatting with `cargo fmt --all`. It is a script, not a Cargo alias.
- Single-package check: `cargo test -p change-radar-core`.
- CI (`.github/workflows/ci.yml`) runs clippy and workspace tests on Ubuntu, macOS, and Windows for pushes to `main`/`master`. Linux needs `libwayland-dev`, `libx11-dev`, `libxkbcommon-dev`, `libfontconfig1-dev`.
- Root `[profile.dev] debug = "line-tables-only"` is intentional: full debug info makes the final GPUI link take many minutes and yields a ~600 MB binary; don't remove it. Release uses full LTO and is slow, so iterate with dev builds.

## Code conventions
- Follow SOLID practices: one responsibility per module/type/function; extend behavior instead of piling conditions into stable code; keep traits small; depend on abstractions and inject dependencies. Keep parsing, Git, indexing, detection, and UI in their own modules/crates.
- Do not add comments of any kind (`//`, `/* */`, `///`, `//!`). Make code self-explanatory through clear names and small, focused functions.
- Use consistent, descriptive, concise names; see `doc/contributing.md` for examples.
- Follow the domain layout in `doc/contributing.md`: core owns events/state/channel, views must not interpret raw engine events (update `AppState` through the reducer), and keep `crates/app/src/main.rs` as bootstrap as views grow. Keep unit tests beside logic in `#[cfg(test)] mod tests`; use `tests/` only for public-API contracts.

## Documentation workflow
- Don't update `README.md` or `doc/` on your own. Docs are stale relative to code (for example, architecture still calls core a stub, commands says only `add` tests exist, README says the app is yet to be added). When a code/config change makes documentation stale, tell the user what needs updating and wait for their go-ahead. Only edit docs when the user explicitly asks.

## Wiring / gotchas
- Default branch is `master` on `origin`; branch from `master` unless the user says otherwise.
- GPUI dependencies in `crates/app/Cargo.toml` are exact-pinned: `gpui = "=0.3.0"`, `gpui-component = "=1.0.0"`, `gpui_platform = "=0.3.0"`. Don't bump casually; follow `UPGRADING.md` and commit `Cargo.lock` with dependency or feature changes.
- Enable `wayland` and `x11` only through the `[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]` entry. Windows/macOS use plain `gpui_platform`. Removing those features or setting `GPUI_HEADLESS` makes GPUI headless: `open_window` logs `window opened` but no visible window appears. On Hyprland verify with `hyprctl clients | grep -i "Change Radar"`.
- GPUI 0.3 shell pattern: use `gpui_platform::application().run(|cx: &mut App| ...)` (no `Application::new()`), call `gpui_component::init(cx)` before opening windows, and make the window root `cx.new(|cx| Root::new(view, window, cx))` where `view = cx.new(...)` implements `Render`.
- There is a dev-only logger in `crates/app/src/logger.rs`: `logger::default_logger()` returns a `Logger` with an injected `TimestampProvider` (`IstClock`, IST via `time`) and `LogWriter` (`StderrLogWriter` in dev, `NoopLogWriter` in release). `error`, `warn`, `info`, `debug`, and `trace` take `format_args!` and print `[YYYY-MM-DD HH:MM:SS IST] LEVEL: message` with ANSI-colored level labels in dev builds; release builds print nothing.
- Changing `gpui_platform` features pulls in Wayland/X11 crates and updates `Cargo.lock`; commit the lockfile with the change. To check feature gating without cross-compiling: `cargo tree -p change-radar-app -e features --target x86_64-pc-windows-msvc` (or `aarch64-apple-darwin`) — only the Linux target should show `gpui_platform feature "wayland"` / `"x11"`. `Cargo.lock` deliberately contains all platforms' crates.
- Root `[profile.dev] debug = "line-tables-only"` is intentional: full debug info makes the final GPUI link take many minutes and yields a ~600 MB binary. Don't remove it. Release profile is full LTO (`codegen-units = 1`, `lto = true`, `panic = "abort"`, `strip = true`), so release builds are slow — use dev builds for iteration.
- `crates/*` library crates are plain Rust with no GPUI dependency. Keep UI/app-specific code in `crates/app`; shared engine types belong in library crates.
- Naming: product name is "Changes Radar" (`crates/core/src/lib.rs` `APP_NAME`), though the window title and README use "Change Radar"; keep naming consistent with surrounding text.
