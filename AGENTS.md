# Working on Porukka

Start with the question in [README.md](README.md) and [#246](https://github.com/rmems/porukka/issues/246). Keep the experiment small enough to rerun locally.

- Preserve the same platforms across both conditions. Keep ballots private and give each voter a fresh view. The simulator decides legality and tallying. Each policy chooses what to say and how to vote.
- Run `python -m unittest -v` from the repository root. Test changes to observation visibility, legal actions, settlement and recorded evidence. Review both fixture traces after a rule change.
- Label fixtures and model runs separately. Preserve failures, deadlocks, model revisions and settings. Keep raw traces, personal data, credentials and model files out of Git.
- Work on an isolated branch, preserve peer work and history, and submit a focused PR. Review changes independently and report what actually ran. Merge, launch paid jobs or publish results only when authorized.
