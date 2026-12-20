# Commands and profiles

Cargo commands are built in. `Cargo.toml` configures dependencies and profiles; it does not define an npm-style `scripts` map. Named shortcuts live in `.cargo/config.toml` as Cargo aliases.

## Aliases

Defined in `.cargo/config.toml`:

| Alias              | Expands to                                  |
| ------------------ | ------------------------------------------- |
| `cargo run-dev`    | `cargo run -p change-radar-app`             |
| `cargo build-dev`  | `cargo build -p change-radar-app`           |
| `cargo check-app`  | `cargo check -p change-radar-app`           |
| `cargo test-all`   | `cargo test --workspace`                    |
| `cargo build-prod` | `cargo build --release -p change-radar-app` |
| `cargo run-prod`   | `cargo run --release -p change-radar-app`   |

List them with `cargo --list`.

## Dev vs production

Profile selection comes from a flag, not from the alias name:

| Command                                                      | Profile                                        | Artifact                          |
| ------------------------------------------------------------ | ---------------------------------------------- | --------------------------------- |
| `cargo build` / `cargo build-dev`                              | `[profile.dev]` (`debug = "line-tables-only"`) | `target/debug/change-radar-app`   |
| `cargo run -p change-radar-app` / `cargo run-dev`              | `[profile.dev]`                                | runs the debug binary             |
| `cargo build --release` / `cargo build-prod`                   | `[profile.release]` (full LTO, stripped)       | `target/release/change-radar-app` |
| `cargo run --release -p change-radar-app` / `cargo run-prod`   | `[profile.release]`                            | runs the release binary           |

- No flag means `[profile.dev]`.
- `--release` means `[profile.release]`.
- `cargo test` inherits dev settings because there is no `[profile.test]`; `cargo test --release` uses release.
- The quickest check is the artifact path: `target/debug/` vs `target/release/`.

## Other plain commands

- `cargo build` — builds all default workspace members.
- `cargo test --workspace` — all tests (currently only scaffold `add` tests).
- `cargo check -p change-radar-app`, `cargo test -p change-radar-core` — focused checks.

## Profile details

Root `Cargo.toml` sets:

```toml
[profile.dev]
debug = "line-tables-only"

[profile.release]
codegen-units = 1
lto = true
panic = "abort"
strip = true
```

Full debug info makes the final GPUI link take many minutes and yields a ~600 MB binary, so line tables are intentional. Release builds use full LTO and stripping, so they are slow — use dev builds for iteration.

## Not present

There is no lint/format config, CI workflow, or separate task runner. Don't assume those commands exist.
