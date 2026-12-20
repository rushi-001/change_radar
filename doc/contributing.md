# Contributing

Contributions are welcome, especially:

- **Real-world test repos.** Import resolution is the foundation of the whole graph, so monorepos with tricky setups (tsconfig paths, barrel files, package `exports`, workspaces) are very valuable.
- **Detector ideas and fixtures.** Examples of AI mistakes with a before/after diff help a lot.
- **False-positive reports.** Findings you would dismiss tell us which rules need tuning.
- **Agent session-log formats** for agents other than Claude Code.

## How to contribute

1. Open an issue to discuss larger changes before starting.
2. Fork the repo and create a branch from `main`.
3. Add or update tests for what you change.
4. Open a pull request with a short description of the problem and the fix.

Please be respectful and constructive in all discussions.

There is no lint/format config, CI workflow, or separate task runner today — see [Commands and profiles](commands.md) for the commands that do exist.

## License

Released under the [MIT License](../LICENSE). Some advanced features (open-PR analysis, custom layer rules, multi-hop blast radius, the optional AI layer) are planned as optional paid add-ons unlocked by an offline license key. The free version includes the review summary, change map, core detectors, and local history analysis.
