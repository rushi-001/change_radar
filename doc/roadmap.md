# Roadmap

The current implementation state is in [Architecture](architecture.md). This is the v1 spec and later plan.

## v1

- [ ] Cold index, import resolution, and incremental graph updates
- [ ] Logic vs mechanical classification
- [ ] Local history index (co-change pairs, hotspots, commit vocabulary)
- [ ] Change map with a stable layout
- [ ] First six detectors: broken callers, hallucinated imports, weakened tests, silenced checks, swallowed errors, added dependencies
- [ ] Scope check
- [ ] Open PR overlap analysis
- [ ] Findings panel, micro-inspector, copy fix prompt, editor jump

## Later

- [ ] Session baseline (measure from when the AI run started, not just `HEAD`)
- [ ] Remaining detectors (reverted changes, conventions, layer rules)
- [ ] Custom rules and multi-hop blast radius
- [ ] Optional AI summaries from a local model or your own API key
- [ ] Python and Go support
- [ ] Bitbucket support
- [ ] Diffrent with AI and without AI code checks

## Performance targets

- Save to updated map in under 300 ms on a 5,000-file repo.
- Cold index under 60 s.
- History index under 30 s for 5,000 commits.
