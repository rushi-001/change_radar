# Overview

> **Status: early development.** The v1 spec and UI design are done and the build is starting. Nothing is released yet. Only the GPUI desktop shell works today — trust [Architecture](architecture.md) and `AGENTS.md` for current implementation state.

## Why

AI agents can change dozens of files in one run. Reading every diff is slow, and the mistakes agents repeat are easy to miss: broken callers, hallucinated imports, weakened tests, silenced type checks, or work that duplicates an open PR.

Change Radar answers three questions, in order:

1. **What changed?** 70 files become "3 logic changes, 41 mechanical, 12 tests/types, 2 config".
2. **What mistakes did the AI make?** Rule-based detectors for common AI failure patterns.
3. **What should I fix?** Findings linked to exact lines, plus a one-click fix prompt to paste back into your agent.

The first screen is a review summary that tells you which five files deserve attention. The dependency graph is the map you drill into after that.

## Features

- **HEAD-based changes.** The first version measures changes as a diff against `HEAD` (working tree plus staged changes); it does not track a session start point yet.
- **Logic vs mechanical classification.** AST-level diffing separates real logic changes from renames, import updates, formatting, and moved code.
- **Change clusters with a reading order.** Files that changed together are grouped, core change first, then its callers.
- **Mistake detectors.** Deterministic rules, each with a severity, exact lines, and evidence.
- **Scope check without AI.** Flags changed files with no traceable link to the task, using the agent's session log, commit messages, and the import graph.
- **Repo history signals.** Co-change pairs, fix-commit hotspots, and recent human edits sharpen the findings.
- **Open PR awareness.** Spots merge conflict risk, duplicated work, and signature clashes with other open PRs.
- **Copy fix prompt.** Bundles all open findings into one structured prompt for Claude Code, Cursor, or any other agent, then re-checks after the agent runs again.
- **Local-first.** Analysis never leaves your machine.

The features above are the v1 target; current implementation state is in [Architecture](architecture.md).

## Screenshots

![Change review screen showing a summary of changes and findings](../public/change-review.png)

*Change review (early UI design): what changed, what went wrong, and what to fix.*

![Repo map view showing the change graph](../public/repo-map.png)

*Repo map (early UI design): drill into the change graph and related files.*

## What it catches

| AI mistake | What it means |
| --- | --- |
| Broke callers with a signature change | Changed a function so code that calls it no longer works. |
| Hallucinated import or API | Imported or called something that does not exist. |
| Weakened or deleted tests | Removed or loosened tests so failures go unnoticed. |
| Re-introduced a reverted change | Brought back code that was deliberately removed before. |
| Conflicts with an open PR | Edits code that another open pull request is also changing. |
| Reimplemented an existing helper | Wrote a new helper when the repo already has one. |
| Silenced the type checker or linter | Added ignores or casts to hide type or lint errors. |
| Swallowed errors | Caught an error without reporting or handling it. |
| Duplicated work in an open PR | Does work that an open pull request already does. |
| Touched a fragile hotspot | Edited a file that often needs fixes or breaks easily. |
| Out of scope | Changed files unrelated to the task. |
| Added dependencies | Pulled in a new package or library. |
| Crossed layers | Made one part of the code depend on a layer it should not. |
| Left stubs | Left placeholder code instead of a real implementation. |
| Left debug code or secrets | Left logs, debug code, or credentials in the change. |
| Bloated a file | Added a lot of code where a smaller change would do. |
| Broke project conventions | Ignored the repo's usual structure, naming, or style. |

Project checks (`tsc`, ESLint, and related tests) also run incrementally on changed files, and their failures show up as high-severity findings.

## How it works

```text
Git history + working tree + import graph + open PRs
                       |
         HEAD diff and AST diff
                       |
    Layer 1: What changed   (classify, cluster, reading order)
    Layer 2: What went wrong (detectors, scope check)
    Layer 3: What to fix     (findings, fix prompt)
```

Everything runs locally. The only optional network call is fetching PR metadata from your own Git host.

## Supported today (v1 target)

- **Languages:** JavaScript and TypeScript repos
- **Git hosts:** GitHub and GitLab
- **Platforms:** macOS, Windows, Linux
- **Agents:** session-log parsing for Claude Code. Any agent works through the pasted-prompt path.
