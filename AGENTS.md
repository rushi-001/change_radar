# AGENTS.md

## What exists today
- Early scaffold. README is the v1 spec/roadmap; the only working feature is the GPUI desktop shell — trust code/config over README for current state.
- Cargo workspace (root `Cargo.toml`, `resolver = "2"`, all crates on Rust `edition = "2024"`). Members are `crates/*`, and `default-members` lists all five, so plain `cargo` commands cover them all.
- Crates: `change-radar-app` (`crates/app`, GPUI desktop binary, only real implementation) plus library crates `change-radar-core`, `change-radar-git`, `change-radar-index`, `change-radar-detectors` (stubs with `add` + dummy test; only `core` has an extra `APP_NAME` constant). There is no engine code yet.
- Legacy Tauri/React code/config has been removed; logo assets live in `public/assets/` and screenshots/logo in `public/` (all tracked). The GPUI app in `crates/app` is the active UI.
- Detailed, topic-based docs are in `doc/` (index at `doc/README.md`); root `README.md` is the public landing page and this file is the agent-facing brief.

## Commands
- Cargo has built-in commands; there is no `package.json` "scripts" section. Named shortcuts live in `.cargo/config.toml` as Cargo aliases: `cargo build-dev` / `cargo run-dev` (dev profile), `cargo build-prod` / `cargo run-prod` (release profile), `cargo check-app`, `cargo test-all`.
- Profile selection is by flag, not by a separate manifest section: no flag means `[profile.dev]` (`target/debug/`), `--release` means `[profile.release]` (`target/release/`). `cargo test` inherits dev settings because there is no `[profile.test]`.
- Plain equivalents: `cargo build` (dev, all default members), `cargo build --release` (production, all default members), `cargo run -p change-radar-app`, `cargo test --workspace`, `cargo check -p change-radar-app`, `cargo test -p change-radar-core`.
- `cargo test --workspace` / `cargo test-all` currently passes only the stubs' trivial `add` tests; a green run says nothing about the GPUI app. Use `cargo check-app` or `cargo run-dev` to verify app changes.
- Lint/format check: `./scripts/check.sh` runs `cargo fmt --all -- --check`, then `cargo clippy --workspace --all-targets -- -D warnings`, then `cargo test --workspace`; run it before committing. Config is root `rustfmt.toml` (edition/style edition 2024); clippy uses default lints with no `clippy.toml`.
- The check is a script, not a cargo alias: cargo aliases cannot chain commands, and the `!` shell-alias form no longer exists (verified against cargo 1.100). CI lives in `.github/workflows/ci.yml`: on every push to `main`/`master` it builds, clippies, and tests the workspace on Ubuntu, macOS, and Windows; the Linux job installs `libwayland-dev`, `libx11-dev`, `libxkbcommon-dev` first.

## Code conventions
- **Follow SOLID practices:** keep each module, type, and function responsible for one thing (Single Responsibility); extend behavior without editing stable code (Open/Closed); make implementations honor trait contracts (Liskov Substitution); keep traits small and focused (Interface Segregation); depend on abstractions and inject dependencies instead of constructing concrete I/O inline (Dependency Inversion).
- **Use consistent, descriptive, concise names** for files, modules, crates, types, functions, variables, and constants: match surrounding naming conventions, state intent clearly, and avoid vague or abbreviated names. See `doc/contributing.md` for full examples.
- **Do not add comments of any kind** (`//`, `/* */`, `///`, `//!`). Make code self-explanatory through clear names and small, focused functions instead.
- Example file names: `git_history.rs`, `file_walker.rs`, `review_config.rs`, `getting_started.md`, `platform_support.md`.
- Example variable names: `changed_files`, `line_count`, `review_summary`, `review_config`.
- Example in `changed_files.rs`:
  ```rust
  fn changed_file_count(changed_files: &[ChangedFile]) -> usize {
      let file_count = changed_files.len();
      file_count
  }
  ```

## Documentation workflow
- Don't update `README.md` or `doc/` on your own. When a code/config change makes documentation stale, tell the user what needs updating and wait for their go-ahead. Only edit docs when the user explicitly asks.

## Wiring / gotchas
- Default branch is `master` on `origin`; branch from `master` unless the user says otherwise.
- GPUI shell is `crates/app/src/main.rs`: dependencies are `gpui = "0.3"`, `gpui-component = "1.0"`, and `gpui_platform = "0.3"`. Linux/FreeBSD enable `features = ["wayland", "x11"]` only through a `[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]` entry in `crates/app/Cargo.toml`; Windows/macOS use the plain dependency and GPUI's native backends with no extra features. Use `gpui_platform::application().run(|cx: &mut App| ...)` (gpui 0.3 has no `Application::new()`), call `gpui_component::init(cx)` before opening windows, and make the window root `cx.new(|cx| Root::new(view, window, cx))` where `view = cx.new(...)` implements `Render`.
- Linux windowing is **not** enabled by `gpui_platform` defaults. Removing `wayland`/`x11` features makes GPUI headless: `open_window` still resolves and logs `window opened` but no visible window appears. `GPUI_HEADLESS` also forces headless. On Hyprland verify with `hyprctl clients | grep -i "Change Radar"`.
- There is a dev-only logger in `crates/app/src/logger.rs`: `logger::default_logger()` returns a `Logger` with an injected `TimestampProvider` (`IstClock`, IST via `time`) and `LogWriter` (`StderrLogWriter` in dev, `NoopLogWriter` in release). `error`, `warn`, `info`, `debug`, and `trace` take `format_args!` and print `[YYYY-MM-DD HH:MM:SS IST] LEVEL: message` with ANSI-colored level labels in dev builds; release builds print nothing.
- Changing `gpui_platform` features pulls in Wayland/X11 crates and updates `Cargo.lock`; commit the lockfile with the change. To check feature gating for another OS without cross-compiling: `cargo tree -p change-radar-app -e features --target x86_64-pc-windows-msvc` (or `aarch64-apple-darwin`) — only the Linux target should show `gpui_platform feature "wayland"` / `"x11"`. `Cargo.lock` deliberately contains all platforms' crates.
- Root `[profile.dev] debug = "line-tables-only"` is intentional: full debug info makes the final GPUI link take many minutes and yields a ~600 MB binary. Don't remove it. Release profile is full LTO (`codegen-units = 1`, `lto = true`, `panic = "abort"`, `strip = true`), so release builds are slow — use dev builds for iteration.
- `crates/*` library crates are plain Rust with no GPUI dependency. Keep UI/app-specific code in `crates/app`; shared engine types belong in library crates.
- Naming: product name is "Changes Radar" (`crates/core/src/lib.rs` `APP_NAME`), though the window title and README use "Change Radar"; keep naming consistent with surrounding text.
