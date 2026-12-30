<p align="center">
  <img src="public/logo.png" alt="AI Change Radar logo" width="160" />
</p>
  <h1 align="center">Change Radar</h1>

**Turn a 70-file AI-generated change into a short, trustworthy review.**

AI Change Radar is a local-first desktop app that tells you what an AI coding agent changed, what it likely got wrong, and what to fix. It works with zero AI by default, using deterministic analysis of your code, your Git history and your repo's open PRs.

> **Status: early development.** The v1 spec and UI design are done and the build is starting. Nothing is released yet. Star or watch the repo to follow progress.

## Table of contents

- [Documentation](#documentation)
- [Screenshots](#screenshots)
- [Why](#why)
- [Features](#features)
- [What it catches](#what-it-catches)
- [How it works](#how-it-works)
- [Tech stack](#tech-stack)
- [Project structure](#project-structure)
- [Privacy](#privacy)
- [Supported today (v1 target)](#supported-today-v1-target)
- [Roadmap](#roadmap)
- [Getting started](#getting-started)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [License](#license)

## Documentation

Detailed, topic-based docs live in [`doc/`](doc/README.md): overview, getting started, commands/profiles, architecture, platform support, troubleshooting, roadmap, privacy, and contributing.

## Screenshots

<p align="center">
  <img src="public/change-review.png" alt="Change review screen showing a summary of changes and findings" width="100%" />
</p>
<p align="center"><em>Change review (early UI design): what changed, what went wrong, and what to fix.</em></p>

<p align="center">
  <img src="public/repo-map.png" alt="Repo map view showing the change graph" width="100%" />
</p>
<p align="center"><em>Repo map (early UI design): drill into the change graph and related files.</em></p>

---

## Why

AI agents can change dozens of files in one run. Reading every diff is slow, and the mistakes agents repeat are easy to miss: broken callers, hallucinated imports, weakened tests, silenced type checks, work that duplicates an open PR.

AI Change Radar answers three questions, in order:

1. **What changed?** 70 files become "3 logic changes, 41 mechanical, 12 tests/types, 2 config".
2. **What mistakes did the AI make?** Rule-based detectors for common AI failure patterns.
3. **What should I fix?** Findings linked to exact lines, plus a one-click fix prompt to paste back into your agent.

The first screen is a review summary that tells you which 5 files deserve attention. The dependency graph is the map you drill into after that.

## Features

- **HEAD-based changes.** The first version measures changes as a diff against `HEAD` (working tree plus staged changes); it does not track a session start point yet.
- **Logic vs mechanical classification.** AST-level diffing separates real logic changes from renames, import updates, formatting and moved code.
- **Change clusters with a reading order.** Files that changed together are grouped, core change first, then its callers.
- **Mistake detectors.** Deterministic rules, each with a severity, exact lines and evidence.
- **Scope check without AI.** Flags changed files with no traceable link to the task, using the agent's session log, commit messages and the import graph.
- **Repo history signals.** Co-change pairs, fix-commit hotspots and recent human edits sharpen the findings.
- **Open PR awareness.** Spots merge conflict risk, duplicated work and signature clashes with other open PRs.
- **Copy fix prompt.** Bundles all open findings into one structured prompt for Claude Code, Cursor or any other agent, then re-checks after the agent runs again.
- **Local-first.** Analysis never leaves your machine.

## What it catches

| AI mistake                            | What it means                                               |
| ------------------------------------- | ----------------------------------------------------------- |
| Broke callers with a signature change | Changed a function so code that calls it no longer works.   |
| Hallucinated import or API            | Imported or called something that does not exist.           |
| Weakened or deleted tests             | Removed or loosened tests so failures go unnoticed.         |
| Re-introduced a reverted change       | Brought back code that was deliberately removed before.     |
| Conflicts with an open PR             | Edits code that another open pull request is also changing. |
| Reimplemented an existing helper      | Wrote a new helper when the repo already has one.           |
| Silenced the type checker or linter   | Added ignores or casts to hide type or lint errors.         |
| Swallowed errors                      | Caught an error without reporting or handling it.           |
| Duplicated work in an open PR         | Does work that an open pull request already does.           |
| Touched a fragile hotspot             | Edited a file that often needs fixes or breaks easily.      |
| Out of scope                          | Changed files unrelated to the task.                        |
| Added dependencies                    | Pulled in a new package or library.                         |
| Crossed layers                        | Made one part of the code depend on a layer it should not.  |
| Left stubs                            | Left placeholder code instead of a real implementation.     |
| Left debug code or secrets            | Left logs, debug code, or credentials in the change.        |
| Bloated a file                        | Added a lot of code where a smaller change would do.        |
| Broke project conventions             | Ignored the repo's usual structure, naming, or style.       |

Project checks (`tsc`, ESLint and related tests) also run incrementally on changed files, and their failures show up as high-severity findings.

## How it works

```
Git history + working tree + import graph + open PRs
                      |
        HEAD diff and AST diff
                      |
   Layer 1: What changed   (classify, cluster, reading order)
   Layer 2: What went wrong (detectors, scope check)
   Layer 3: What to fix     (findings, fix prompt)
```

Everything runs locally. The only optional network call is fetching PR metadata from your own Git host.

## Tech stack

| Layer             | Technology                    |
| ----------------- | ----------------------------- |
| Desktop shell     | GPUI (Rust)                   |
| Core engine       | Rust                          |
| Parsing           | Tree-sitter                   |
| Import resolution | `oxc_resolver`                |
| Git and history   | `git2` (libgit2)              |
| Live graph        | `petgraph`                    |
| Persistence       | SQLite (`rusqlite`, WAL mode) |
| File watching     | `notify` + `ignore`           |
| UI                | GPUI                          |

## Project structure

```text
change_radar/
├── crates/                   # Rust crates (Cargo workspace members)
│   ├── core/                 # change-radar-core: shared types and orchestration
│   ├── git/                  # change-radar-git: Git and history access
│   ├── index/                # change-radar-index: parsing, imports, graph, SQLite
│   └── detectors/            # change-radar-detectors: rule-based detectors
├── public/                   # static assets (logos, screenshots)
├── Cargo.toml                # Cargo workspace root
└── Cargo.lock
```

- `crates/*` are Rust libraries plus the GPUI desktop app (to be added).
- `cargo build` from the repo root builds every crate.

## Privacy

- Code, Git history and analysis results stay on your machine.
- The optional PR metadata request goes only to your own GitHub or GitLab host.
- Your Git host token is stored in the OS keychain.
- With no token, the app still works from fetched PR refs, just without PR titles.

## Supported today (v1 target)

- **Languages:** JavaScript and TypeScript repos
- **Git hosts:** GitHub and GitLab
- **Platforms:** macOS, Windows, Linux
- **Agents:** session-log parsing for Claude Code. Any agent works through the pasted-prompt path.

## Roadmap

**v1**

- [ ] Cold index, import resolution and incremental graph updates
- [ ] Logic vs mechanical classification
- [ ] Local history index (co-change pairs, hotspots, commit vocabulary)
- [ ] Change map with a stable layout
- [ ] First six detectors: broken callers, hallucinated imports, weakened tests, silenced checks, swallowed errors, added dependencies
- [ ] Scope check
- [ ] Open PR overlap analysis
- [ ] Findings panel, micro-inspector, copy fix prompt, editor jump

**Later**

- [ ] Session baseline (measure from when the AI run started, not just `HEAD`)
- [ ] Remaining detectors (reverted changes, conventions, layer rules)
- [ ] Custom rules and multi-hop blast radius
- [ ] Optional AI summaries from a local model or your own API key
- [ ] Python and Go support
- [ ] Bitbucket support
- [ ] Diffrent with AI and without AI code checks

**Performance targets:** save to updated map in under 300 ms on a 5,000-file repo, cold index under 60 s, and history index under 30 s for 5,000 commits.

## Getting started

There is no release yet. The project is an early scaffold: the GPUI desktop shell opens, but the analysis features (Git/index/detectors/graph) are not implemented yet.

### Prerequisites

- [Rust](https://rustup.rs/) (stable toolchain)
- Git
- A working desktop session for GPUI (Wayland or X11 on Linux; macOS/Windows are supported by GPUI)

### Step-by-step: build and run

1. **Clone the repository**

   ```bash
   git clone https://github.com/rushi-001/change_radar.git
   cd changes_radar
   ```

2. **Build the workspace**

   From the repo root:

   ```bash
   cargo build
   ```

   This builds the default workspace members (the GPUI app and the library crates).

3. **Run the desktop app**

   ```bash
   cargo run -p change-radar-app
   ```

   You should see a desktop window with the message: `Hello from Change Radar (GPUI)`. This confirms the GPUI shell is running.

4. **Run tests (optional, for development)**

   ```bash
   cargo test --workspace
   ```

5. **Run a focused check while developing (optional)**

   ```bash
   cargo check -p change-radar-app
   cargo test -p change-radar-core
   ```

### Dev vs production builds

Cargo has no npm-style `scripts` section in `Cargo.toml`. Commands are built in, and the profile is selected by a flag:

| Command | Profile | Artifact |
| --- | --- | --- |
| `cargo build` / `cargo build-dev` | `[profile.dev]` (`debug = "line-tables-only"`) | `target/debug/change-radar-app` |
| `cargo run -p change-radar-app` / `cargo run-dev` | `[profile.dev]` | runs the debug binary |
| `cargo build --release` / `cargo build-prod` | `[profile.release]` (full LTO, stripped) | `target/release/change-radar-app` |
| `cargo run --release -p change-radar-app` / `cargo run-prod` | `[profile.release]` | runs the release binary |

The short names are Cargo aliases in `.cargo/config.toml`; other aliases are `cargo check-app` and `cargo test-all`. No flag means dev, `--release` means production. `cargo test` inherits dev settings because there is no `[profile.test]`.

### What works right now

- `crates/app` (`change-radar-app`): GPUI desktop shell that opens a hello window.
- `crates/core`, `crates/git`, `crates/index`, `crates/detectors`: Rust library crates (scaffolds/placeholders for the planned engine).

### Notes

- Build artifacts are written to `target/` at the repo root.
- The previous Tauri/React web code/config has been removed; logo assets were moved to `public/assets/`. The GPUI desktop app in `crates/app` is the active UI.
- Platform support is decoupled in `crates/app/Cargo.toml`: Wayland/X11 features are enabled only for Linux/FreeBSD; Windows and macOS use GPUI's native platform crates with no extra features. The app code (`gpui_platform::application()`) is the same on every OS.
- Commands may change as the project evolves, but the commands above match the current workspace setup.

## Troubleshooting

### The app logs "window opened" but no window appears (Linux)

`gpui_platform` does not enable Linux display backends by default. Without them GPUI runs headless: `open_window` still succeeds, so the dev-only log line is misleading. `crates/app/Cargo.toml` enables them only for Linux/FreeBSD:

```toml
[dependencies]
gpui_platform = "0.3"

[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]
gpui_platform = { version = "0.3", features = ["wayland", "x11"] }
```

Windows and macOS use the plain `gpui_platform = "0.3"` dependency and GPUI's native backends — no extra features are needed there. Changing features updates `Cargo.lock`; commit it. `GPUI_HEADLESS` also forces headless mode, so make sure it is unset when you want a real window. On Hyprland, verify with:

```bash
hyprctl clients | grep -i "Change Radar"
```

You should see a mapped, visible `Change Radar` window.

### The final `cargo build` step is extremely slow

The root `Cargo.toml` sets:

```toml
[profile.dev]
debug = "line-tables-only"
```

Full debug info makes the final link of the large GPUI binary take many minutes and produces a much bigger executable. Line tables keep backtraces useful while keeping dev builds practical.

## Contributing

Contributions are welcome, especially:

- **Real-world test repos.** Import resolution is the foundation of the whole graph, so monorepos with tricky setups (tsconfig paths, barrel files, package `exports`, workspaces) are very valuable.
- **Detector ideas and fixtures.** Examples of AI mistakes with a before/after diff help a lot.
- **False-positive reports.** Findings you would dismiss tell us which rules need tuning.
- **Agent session-log formats** for agents other than Claude Code.

How to contribute:

1. Open an issue to discuss larger changes before starting.
2. Fork the repo and create a branch from `master`.
3. Add or update tests for what you change.
4. Open a pull request with a short description of the problem and the fix.

Please be respectful and constructive in all discussions.

## License

Released under the [MIT License](LICENSE).

Some advanced features (open-PR analysis, custom layer rules, multi-hop blast radius, the optional AI layer) are planned as optional paid add-ons unlocked by an offline license key. The free version includes the review summary, change map, core detectors and local history analysis.
