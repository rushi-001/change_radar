# Privacy

- Code, Git history, and analysis results stay on your machine.
- The optional PR metadata request goes only to your own GitHub or GitLab host.
- Your Git host token is stored in the OS keychain.
- With no token, the app still works from fetched PR refs, just without PR titles.

Change Radar is local-first. The only network call is optional PR metadata fetching; see [Overview](overview.md) for how that fits into the analysis pipeline.
