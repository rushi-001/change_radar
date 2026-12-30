# Troubleshooting

See also [Platform support](platform_support.md) and [Commands and profiles](commands.md).

## The app logs "window opened" but no window appears (Linux)

`gpui_platform` does not enable Linux display backends by default. Without them GPUI runs headless: `open_window` still succeeds, so the dev-only log line is misleading. `crates/app/Cargo.toml` enables them only for Linux/FreeBSD:

```toml
[dependencies]
gpui_platform = "0.3"

[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]
gpui_platform = { version = "0.3", features = ["wayland", "x11"] }
```

Windows and macOS use the plain `gpui_platform = "0.3"` dependency and GPUI's native backends — no extra features are needed there. Changing features updates `Cargo.lock`; commit it. `GPUI_HEADLESS` also forces headless mode, so make sure it is unset when you want a real window.

On Hyprland, verify with:

```bash
hyprctl clients | grep -i "Change Radar"
```

You should see a mapped, visible `Change Radar` window.

## The final `cargo build` step is extremely slow

The root `Cargo.toml` sets:

```toml
[profile.dev]
debug = "line-tables-only"
```

Full debug info makes the final link of the large GPUI binary take many minutes and produces a much bigger executable. Line tables keep backtraces useful while keeping dev builds practical. Release builds use full LTO and stripping, so they are intentionally slower; use dev builds for iteration. See [Commands and profiles](commands.md).
