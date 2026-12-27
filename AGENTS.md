# AGENTS.md

This is the repository contribution contract. See @CLAUDE.md for host-specific guidance. The operator defines the authorized scope. Use the existing task context and tracker when supplied. [README.md](README.md) describes the project and [the research plan](docs/research.md) and [public roadmap](https://github.com/rmems/porukka/issues/246) define the proposed experiments. Learned recommendations cannot authorize execution, spending, or verification.

## Local collaboration (allowed)

- Confirm the repository, assigned checkout and branch, base and upstream before editing or publishing. Inspect existing changes and peer ownership. Each independent writer owns one isolated checkout and branch. Read-only helpers may share a checkout.
- Preserve live assignments and all work in progress. Merge, rebase, and cherry-pick compatible peer work into your assigned branch. Commit or stash your own changes before integration that would put them at risk, and use the normal continue, abort, or quit commands to recover.
- Treat overlap as a signal to coordinate with the owner. Agree on a split, sequence, or handoff, pick one integration owner, and process stacked PRs from the bottom up. Use the shared lease store when configured. Otherwise coordinate and handle recovery through the harness’s existing channels.
- Scoped implementation authorizes ordinary local changes, tested commits, pushes, and reviewable PRs unless the operator withholds an action. Use authorized host tools. Registration, wrappers, and hooks are optional.

## Enforcement layers

The harness owns workers, checkouts, scheduling, model serving, and execution permissions. Rust owns coordination through one same-host SQLite store and applies helper-specific identity, WIP, repository-target, lease, and process checks. See the [CLI contract](docs/cli-contract.md) and [safety model](docs/safety-model.md) for the enforcement boundaries and advisory signals.

Optional hooks enforce those checks on recognized commands. Host scripts and opaque API payloads can exceed what a helper inspects. Opt-in hook installation preserves unrelated hooks. See [installation and migration](docs/install.md), [ADR 0001](docs/adr/0001-rust-only-v1-runtime-and-babysit-pr-boundary.md), and the [timeout policy](docs/timeout-policy.md) for historical and recovery details.

## Remote GitHub merges

GitHub owns remote authorization, repository rules, reviews, required checks, and merge policy. Perform a merge only when the operator or established automation policy authorizes it. Remote-only operations require no local checkout. Change repository settings or release only when separately authorized.

Never use bare `git push --force` or `git push -f`. Use `--force-with-lease` only for an authorized rewrite of your own branch after verifying the branch, remote, and exact expected remote ref. Reconcile unexpected peer pushes first. Preserve shared history and contributor credit.

## Attribution semantics

The primary Git author identifies the responsible contributor. Use the actual human or agent identity. Add an `Agent` or `Co-authored-by` trailer only when the identity and contribution are accurate. A model name alone does not identify the agent that performed the work.

Audit the submitted PR commits relative to their base, excluding synthetic review merges and test fixtures. Review replies reporting a pushed fix include the real SHA and agent attribution. Coordination and no-code messages need no SHA. The [attribution formatter](SKILL.md#reply-attribution) is optional.

## Source ownership

Keep local integrity and coordination checks in `crates/porukka-core` and cover the branch, path, and WIP risks of new mutations. Use Git subprocesses. The `crates/porukka` CLI parses arguments, calls core, and maps results to human output, JSON, and exit codes. Keep portable agent procedures in [SKILL.md](SKILL.md).

## Session Completion

Publish a verified checkpoint or reviewable PR when authorized. Before claiming readiness, obtain independent review appropriate to the change, run the relevant native gates, address actionable findings, and inspect current GitHub checks. See the [review checklist](REVIEW.md).

Report the real pushed SHA, verified local and hosted checks, review state, and any failed or unrun gates. Report rejected pushes and incomplete handoffs as such. Keep reporting in the existing tracker or requested channel. The installed companion `babysit-pr` skill handles optional monitoring.
