# Platform support

## How the app stays platform-agnostic

The app code is the same on every OS: `gpui_platform::application()` selects the native backend internally. Only the Cargo features differ, and they are gated by target in `crates/app/Cargo.toml`.

```toml
[dependencies]
gpui = "0.3"
gpui-component = "1.0"
gpui_platform = "0.3"

[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]
gpui_platform = { version = "0.3", features = ["wayland", "x11"] }
```

Cargo features are additive per target:

- **Linux/FreeBSD:** base dependency plus `wayland`/`x11` features.
- **Windows/macOS:** only the plain `gpui_platform = "0.3"` dependency; GPUI's own `cfg` selects `WindowsPlatform` / `MacPlatform`. No Wayland/X11 code is compiled.

No separate source files are needed today. If platform-specific behavior is added later, use `#[cfg(target_os = "...")]` modules or target-specific dependencies.

## Linux headless gotcha

`gpui_platform` does not enable Linux display backends by default. Without the `wayland`/`x11` features, GPUI runs headless: `open_window` still resolves and dev builds print `window opened`, but no visible window appears. `GPUI_HEADLESS` also forces headless mode, so unset it when you want a real window.

On Hyprland, verify with:

```bash
hyprctl clients | grep -i "Change Radar"
```

You should see a mapped, visible window. See [Troubleshooting](troubleshooting.md) for more.

## Lockfile and verification

Changing `gpui_platform` features pulls in Wayland/X11 crates and updates `Cargo.lock`; commit the lockfile with the change. `Cargo.lock` deliberately contains all platforms' crates — it is platform-agnostic.

To check feature gating without cross-compiling:

```bash
cargo tree -p change-radar-app -e features --target x86_64-unknown-linux-gnu
# shows gpui_platform feature "wayland" and "x11"

cargo tree -p change-radar-app -e features --target x86_64-pc-windows-msvc
cargo tree -p change-radar-app -e features --target aarch64-apple-darwin
# show only gpui_platform feature "default" / "multithreaded"
```
