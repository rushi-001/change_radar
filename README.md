<p align="center">
  <img src="public/logo.png" alt="AI Change Radar logo" width="160" />
</p>
  <h1 align="center">Change Radar</h1>

**Turn a 70-file AI-generated change into a short, trustworthy review.**

AI Change Radar is a local-first desktop app that tells you what an AI coding agent changed, what it likely got wrong, and what to fix. It works with zero AI by default, using deterministic analysis of your code, your Git history and your repo's open PRs.

> **Status: early development.** The v1 spec and UI design are done and the build is starting. Nothing is released yet. Star or watch the repo to follow progress.

## Table of contents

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
- [Contributing](#contributing)
- [License](#license)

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

- **Session baseline.** Changes are measured from when you started the AI run, not just from `HEAD`, so agent commits don't hide anything.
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
        Session baseline and AST diff
                      |
   Layer 1: What changed   (classify, cluster, reading order)
   Layer 2: What went wrong (detectors, scope check)
   Layer 3: What to fix     (findings, fix prompt)
```

Everything runs locally. The only optional network call is fetching PR metadata from your own Git host.

## Tech stack

| Layer             | Technology                    |
| ----------------- | ----------------------------- |
| Desktop shell     | Tauri v2                      |
| Core engine       | Rust                          |
| Parsing           | Tree-sitter                   |
| Import resolution | `oxc_resolver`                |
| Git and history   | `git2` (libgit2)              |
| Live graph        | `petgraph`                    |
| Persistence       | SQLite (`rusqlite`, WAL mode) |
| File watching     | `notify` + `ignore`           |
| UI                | React, TypeScript, Canvas2D   |

## Project structure

```text
change_radar/
├── src/                      # React + TypeScript UI
│   ├── assets/               # logos and UI assets (also used as app icons)
│   ├── App.tsx
│   └── main.tsx
├── src-tauri/                # Tauri v2 desktop shell (Rust binary + IPC)
│   ├── src/lib.rs            # Tauri commands and app setup
│   ├── src/main.rs           # desktop entrypoint
│   ├── capabilities/
│   ├── icons/                # generated bundle icons
│   ├── tauri.conf.json
│   └── Cargo.toml
├── crates/                   # Rust library crates (Cargo workspace members)
│   ├── core/                 # change-radar-core: shared types and orchestration
│   ├── git/                  # change-radar-git: Git and history access
│   ├── index/                # change-radar-index: parsing, imports, graph, SQLite
│   └── detectors/            # change-radar-detectors: rule-based detectors
├── public/                   # static frontend assets
├── index.html
├── package.json
├── vite.config.ts
├── tsconfig.json
├── Cargo.toml                # Cargo workspace root
└── Cargo.lock
```

- `src/` and `src-tauri/` form the single desktop app: React frontend and Tauri shell.
- `crates/*` are plain Rust libraries with no Tauri dependency; the app links `change-radar-core`.
- `cargo build` from the repo root builds every crate; `npm run tauri dev` runs the desktop app.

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
- [ ] Session baseline and logic vs mechanical classification
- [ ] Local history index (co-change pairs, hotspots, commit vocabulary)
- [ ] Change map with a stable layout
- [ ] First six detectors: broken callers, hallucinated imports, weakened tests, silenced checks, swallowed errors, added dependencies
- [ ] Scope check
- [ ] Open PR overlap analysis
- [ ] Findings panel, micro-inspector, copy fix prompt, editor jump

**Later**

- [ ] Remaining detectors (reverted changes, conventions, layer rules)
- [ ] Custom rules and multi-hop blast radius
- [ ] Optional AI summaries from a local model or your own API key
- [ ] Python and Go support
- [ ] Bitbucket support
- [ ] Diffrent with AI and without AI code checks

**Performance targets:** save to updated map in under 300 ms on a 5,000-file repo, cold index under 60 s, and history index under 30 s for 5,000 commits.

## Getting started

There is no release yet. To build from source once the first milestone lands:

```bash
git clone https://github.com/rushi-001/change_radar.git
cd ai-change-radar

# prerequisites: Rust (stable), Node.js 20+, and the Tauri v2 system dependencies
npm install
npm run tauri dev
```

> These commands are the planned setup and may change as the project scaffolding is finalized.

## Contributing

Contributions are welcome, especially:

- **Real-world test repos.** Import resolution is the foundation of the whole graph, so monorepos with tricky setups (tsconfig paths, barrel files, package `exports`, workspaces) are very valuable.
- **Detector ideas and fixtures.** Examples of AI mistakes with a before/after diff help a lot.
- **False-positive reports.** Findings you would dismiss tell us which rules need tuning.
- **Agent session-log formats** for agents other than Claude Code.

How to contribute:

1. Open an issue to discuss larger changes before starting.
2. Fork the repo and create a branch from `main`.
3. Add or update tests for what you change.
4. Open a pull request with a short description of the problem and the fix.

Please be respectful and constructive in all discussions.

## License

Released under the [MIT License](LICENSE).

Some advanced features (open-PR analysis, custom layer rules, multi-hop blast radius, the optional AI layer) are planned as optional paid add-ons unlocked by an offline license key. The free version includes the review summary, change map, core detectors and local history analysis.
