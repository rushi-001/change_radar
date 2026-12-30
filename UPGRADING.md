# Upgrading GPUI and gpui-component

GPUI's API changes often. The desktop dependencies in `crates/app/Cargo.toml` are pinned to exact crates.io releases so a routine build cannot silently move to an incompatible release:

```toml
gpui = "=0.3.0"
gpui-component = "=1.0.0"
gpui_platform = "=0.3.0"
```

The Linux/FreeBSD target-specific entry pins `gpui_platform` to the same exact release:

```toml
[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]
gpui_platform = { version = "=0.3.0", features = ["wayland", "x11"] }
```

`Cargo.lock` records the full resolved graph and checksums for those pins. Commit both `crates/app/Cargo.toml` and `Cargo.lock` whenever you bump them.

## Why exact pins

A range such as `gpui = "0.3"` accepts any `0.3.x` release, and `gpui-component = "1.0"` accepts any `1.x` release. That lets a fresh checkout or `cargo update` pull a newer release with breaking API changes without any change to this repository. Exact `=` requirements and the committed lockfile prevent that; upgrades only happen when someone changes the pins on purpose.

## Upgrade steps

1. **Check the releases first.** Read the upstream release notes or changelog for `gpui`, `gpui_platform`, and `gpui-component`. Pick versions that are meant to work together. `gpui` and `gpui_platform` should stay on the same release series, and `gpui-component` must support the chosen `gpui` version. Check the matching `gpui-component` release's dependency on `gpui`.
2. **Create a branch from `master`.**
3. **Update every pin in `crates/app/Cargo.toml`.** Change the exact versions in `[dependencies]` and in the Linux/FreeBSD target section. Keep the `wayland` and `x11` features only in the target-specific entry; Windows and macOS must keep using plain `gpui_platform` with no extra features.
4. **Update the lockfile.** From the repo root:

   ```bash
   cargo update -p gpui -p gpui-component -p gpui_platform
   ```

   Or run `cargo check-app`; if a pin changed, Cargo re-resolves the affected packages and updates `Cargo.lock`. Do not edit `Cargo.lock` by hand. If Cargo reports a conflict, check that the chosen versions satisfy each other's requirements.
5. **Fix compile errors in `crates/app`.** The GPUI 0.3 shell pattern in `crates/app/src/main.rs` is:

   - run the app with `gpui_platform::application().run(|cx: &mut App| ...)`, since GPUI 0.3 has no `Application::new()`;
   - call `gpui_component::init(cx)` before opening windows;
   - make the window root with `cx.new(|cx| Root::new(view, window, cx))`, where `view = cx.new(...)` implements `Render`.

   Adjust these or other API calls as the release notes require. Keep app-specific UI code in `crates/app`; library crates stay free of GPUI.
6. **Verify all build and test commands pass:**

   ```bash
   cargo check-app
   cargo build-dev
   cargo test-all
   ```

7. **Check platform feature gating.** Only the Linux/FreeBSD target should enable `wayland` and `x11`:

   ```bash
   cargo tree -p change-radar-app -e features --target x86_64-unknown-linux-gnu
   cargo tree -p change-radar-app -e features --target x86_64-pc-windows-msvc
   cargo tree -p change-radar-app -e features --target aarch64-apple-darwin
   ```

   The Linux output should include `gpui_platform feature "wayland"` and `"x11"`; the Windows and macOS outputs should not. If a version bump changes features or pulls in new crates, commit the updated `Cargo.lock` with the change.
8. **Run the app from a terminal** with its log output visible:

   ```bash
   cargo run-dev
   ```

   Confirm the dev logs (with IST timestamps and colored level labels) include `starting GPUI`, `GPUI launched`, `window opened`, and `window requested`, and that a visible `Change Radar` window appears. Make sure `GPUI_HEADLESS` is unset. On Hyprland, verify with:

   ```bash
   hyprctl clients | grep -i "Change Radar"
   ```

   If the logs say `window opened` but no window appears, see `doc/troubleshooting.md` and `doc/platform_support.md`.
9. **Commit** the updated `crates/app/Cargo.toml`, `Cargo.lock`, and any code fixes together, with a short description of the version bump and the API changes handled.

## If a bump goes wrong

Revert the upgrade commit, or restore the previous manifests and lockfile:

```bash
git checkout -- crates/app/Cargo.toml Cargo.lock
```

The exact pins keep builds reproducible, so reverting those two files restores the previous dependency graph.

## Keeping versions pinned in the future

Do not loosen the pins back to ranges such as `"0.3"` or `"1.0"` to fix a build, and do not run `cargo update` without also changing the pins in `crates/app/Cargo.toml`. If you switch a dependency to a Git source, pin a full commit hash with `rev = "<commit>"`, never a branch name or mutable tag.
