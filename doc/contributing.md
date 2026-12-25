# Contributing

Contributions are welcome, especially:

- **Real-world test repos.** Import resolution is the foundation of the whole graph, so monorepos with tricky setups (tsconfig paths, barrel files, package `exports`, workspaces) are very valuable.
- **Detector ideas and fixtures.** Examples of AI mistakes with a before/after diff help a lot.
- **False-positive reports.** Findings you would dismiss tell us which rules need tuning.
- **Agent session-log formats** for agents other than Claude Code.

## How to contribute

1. Open an issue to discuss larger changes before starting.
2. Fork the repo and create a branch from `master`.
3. Add or update tests for what you change.
4. Run `./scripts/check.sh` and make sure formatting, lints, and tests pass.
5. Open a pull request with a short description of the problem and the fix.

Please be respectful and constructive in all discussions.

CI builds, lints, and tests the workspace on Ubuntu, macOS, and Windows on every push to `main` or `master` (`.github/workflows/ci.yml`); `./scripts/check.sh` is the local gate — see [Commands and profiles](commands.md) for details.

## Code conventions

### Follow SOLID practices

- **Single Responsibility:** each module, type, and function has one reason to change. Keep parsing, Git access, detection, and UI in their own crates/modules.
- **Open/Closed:** add new behavior through new types or implementations rather than editing stable, tested code.
- **Liskov Substitution:** every implementation of a trait must honor its contract and work wherever that trait is expected.
- **Interface Segregation:** define small, focused traits so callers do not depend on methods they do not use.
- **Dependency Inversion:** high-level logic depends on abstractions, not concrete I/O; accept dependencies as parameters instead of constructing them inside.

Prefer depending on a small trait injected by the caller:

```rust
trait GitHistory {
    fn changed_files(&self) -> Vec<String>;
}

fn list_changed_files(history: &impl GitHistory) -> Vec<String> {
    history.changed_files()
}
```

Avoid tying the function to a concrete Git client created inside it:

```rust
fn list_changed_files(repo_path: &Path) -> Vec<String> {
    GitClient::open(repo_path).changed_files()
}
```

### Use consistent, descriptive, concise names

- **Consistent:** match the naming conventions used by surrounding files, modules, crates, types, functions, variables, and constants.
- **Descriptive:** file, module, variable, function, type, and constant names should state what they contain or do instead of being vague or abbreviated.
- **Concise:** choose the shortest clear name; avoid unnecessary words or filler while keeping intent obvious.

File name examples: `git_history.rs`, `file_walker.rs`, `review_config.rs`, `getting_started.md`, `platform_support.md`.

Variable name examples: `changed_files`, `line_count`, `review_summary`, `review_config`.

Example in `changed_files.rs`:

```rust
fn changed_file_count(changed_files: &[ChangedFile]) -> usize {
    let file_count = changed_files.len();
    file_count
}
```

### Do not add comments

Do not add comments of any kind: line comments (`//`), block comments (`/* */`), documentation comments (`///`), or inner documentation comments (`//!`). Express intent through consistent, descriptive, concise names and small, focused functions instead.

## License

Released under the [MIT License](../LICENSE). Some advanced features (open-PR analysis, custom layer rules, multi-hop blast radius, the optional AI layer) are planned as optional paid add-ons unlocked by an offline license key. The free version includes the review summary, change map, core detectors, and local history analysis.
