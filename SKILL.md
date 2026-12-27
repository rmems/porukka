---
name: porukka
description: Use when discovering GitHub or Linear work, spawning isolated worker agents, running Safe Issue → Verified Commit or PR handoff, or applying porukka safety rules (assigned-worktree local integration, force-with-lease only). Portable procedure for the porukka Rust coordination core; not a security boundary.
---

# Porukka agent skill

Installable agent skill for the `porukka` Rust coordination core. Directory name and frontmatter `name` are both `porukka`. Install with [`scripts/install-skill.sh`](scripts/install-skill.sh); see [`docs/install.md`](docs/install.md).

[`AGENTS.md`](AGENTS.md) is the authoritative repository contribution and autonomy contract. This portable skill supplies platform-neutral procedures and must not broaden or relax that policy.

The [research plan](docs/research.md) describes future evaluation workflows. Only report verified outcomes from actual runs. A proposed role, model recommendation or experiment plan grants no tool access.

## When to use

Use this skill when:
- Discovering a maintainer Linear task, a contributor GitHub issue, or an existing pull request
- Spawning worker subagents for code changes
- Integrating compatible peer work into an assigned feature-branch worktree
- Running [Safe Issue → Verified Commit](docs/workflows/safe-issue-verified-commit.md) then [Safe Verified Commit → PR](docs/workflows/safe-verified-commit-to-pr.md)
- Formatting attributed PR review replies and peer coordination messages (`porukka attribution format`; [Reply attribution](#reply-attribution))
- Handing a pull request to the installed companion `babysit-pr` skill when interactive monitoring is needed
- Reporting results back to the operator

## Collaboration policy

Read [`AGENTS.md`](AGENTS.md) for ownership, WIP protection, attribution and authorized publication. Reuse suitable harness-owned checkouts and existing task context. Independent writers need separate checkouts; read-only reviewers do not. No tracker installation, exact-base reset or porukka binary is a prerequisite for working with the host's authorized tools.

### Branch/worktree pre-edit checklist

Verify the assigned repository, checkout and branch. Inspect existing changes and peer ownership. Preserve WIP, negotiate overlapping work, and use merge/rebase/cherry-pick for normal integration. Register the checkout when using the shared lease store. The harness chooses its path; a managed porukka root is unnecessary.

### Validation and publication

Run focused tests while implementing. Publish useful checkpoints or drafts with their real test status. Before claiming readiness, review the change independently and run the relevant native gates on the submitted tree (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`). Inspect current GitHub checks and report failures, pending work and unavailable platform coverage. A checkpoint is not merge readiness; no extra tracker or metadata gate is needed to save it.

GitHub owns remote merge permissions. Porukka helpers admit remote operations without requiring a local branch; the operator's authorization still determines whether an agent should perform them. Local checkout-changing actions retain ownership safeguards. This skill does not authorize a merge merely because a PR is ready.

### Final status guidance

When handing off a pull request, report:

- **PR status:** Open / Ready for review / Blocked
- **Residual issues:** List of unresolved CI failures, review comments, or blockers
- **Agent attribution:** Every automated PR comment and thread reply uses the templates below

A worker or companion-skill monitoring agent reports PR status truthfully and does not take credit for merges performed by another actor. Do not invent a SHA for a message that did not land code.

### Reply attribution

Automated review-thread replies, optional PR-level summary comments, and peer coordination messages must identify **which automation stack** responded. When discussing committed or pushed work, they must also identify **which commit** with an actual SHA. Attribution is transparency, not GitHub App impersonation and not a change to Git `user.name` / `user.email`.

Do not merge, approve, or auto-resolve a thread as a side effect of posting a reply. Intent, dependency, overlap/help, and handoff messages may be posted before any code or pushed SHA exists. Post a review-fix reply only after a successful push, and include that pushed SHA. A local HEAD SHA after a failed or rejected push is not a completion SHA. Never fabricate a SHA.

#### Configuration

Platforms set identity without forking these templates. Empty values fall back to the default so attribution cannot become blank noise.

| Key | Env | Type | Default | Purpose |
| --- | --- | --- | --- | --- |
| `agent_id` / `attribution` | `PORUKKA_AGENT_ID`, else `PORUKKA_ATTRIBUTION` | string | `porukka agent` | Identity line on replies |
| `task_id` | `PORUKKA_TASK_ID`, else `--task` | string | omitted | Linear or issue id when one exists |
| `branch` | `PORUKKA_BRANCH`, else `--branch` | string | omitted | Assigned branch when one exists |
| `session_id` | `PORUKKA_SESSION_ID`, else `--session` | string | omitted | Agent session id when one exists |
| `include_sha_on_fix` | `PORUKKA_INCLUDE_SHA_ON_FIX` | bool | `true` | Callers intend to attach a SHA after code fixes. Review-fix replies after a successful push still include that SHA. Coordination messages omit it. |
| `attribution_placement` | `PORUKKA_ATTRIBUTION_PLACEMENT` | `footer` \| `header` | `footer` | Where the line goes |

Override `agent_id` with `PORUKKA_AGENT_ID` (or `porukka attribution format --agent-id ...`). Do not copy this skill to change the label.

| Platform | Example `agent_id` |
| --- | --- |
| Generic default | `porukka agent` |
| Claude Code | `Claude Code: porukka agent` |
| Codex | `Codex: porukka agent` |
| OpenClaw | `OpenClaw: porukka agent` |

The `{platform}: porukka agent` shape keeps a single colon when the formatter appends `: fixed in <sha>`.

#### Templates

Render with `porukka attribution format` so platforms do not fork reply logic. Human mode prints the body to post. `--json` wraps it in the v1 envelope (`command`: `attribution.format`).

Thread reply after a successful push (default footer):

```bash
porukka attribution format --body "Fixed the branch check and added the mismatch regression test." --commit-sha abc1234
```

```text
Fixed the branch check and added the mismatch regression test.

---
porukka agent: fixed in abc1234
```

Thread reply when no code change landed — omit `--commit-sha`; do not invent a SHA:

```bash
porukka attribution format --body "No code change: the check already covers this path."
```

```text
No code change: the check already covers this path.

---
porukka agent
```

Peer coordination (intent, dependency, overlap/help, handoff, conflict) — include real task/branch/session identity; omit `--commit-sha`; do not wait for a push:

```bash
porukka attribution format --body "Overlap: I own SKILL.md Reply attribution templates; RM-145 owns the rest of SKILL.md." --task RM-128 --branch cursor/reply-attribution-config-6e46 --session bc-fa8ed877
```

```text
Overlap: I own SKILL.md Reply attribution templates; RM-145 owns the rest of SKILL.md.

---
porukka agent | task RM-128 | branch cursor/reply-attribution-config-6e46 | session bc-fa8ed877
```

Optional PR-level summary comment (`--pr-comment` uses a blank line instead of `---`):

```bash
porukka attribution format --pr-comment --body "Ready for review." --commit-sha abc1234
```

```text
Ready for review.

porukka agent: fixed in abc1234
```

`--placement header` puts the identity line above the body. `--agent-id` overrides the env default for one reply.

SHA policy: include `--commit-sha` only when referring to committed or pushed work, and only with a real object id. Review replies that report a code fix must use the SHA from a successful push; do not omit it after that push, and do not invent one. Coordination messages and replies with no code change omit `--commit-sha`. If a SHA is passed to the formatter, it is always rendered so a real fix cannot be dropped. Peers do not need a push before they can talk.

### Collaboration watchlist (view only)

`porukka watchlist list|check|check-all` reads the shared lease store (`PORUKKA_LEASE_PATH`, default `{user_data}/writ/leases.db`). It does **not** write `watchlist.json`, `watched.json`, or `pr-babysit` state.

- **Source of ownership:** lease rows from `porukka worktree register`, plus the `coord_claims` / `coord_messages` tables that `porukka coord announce` adds to the same store. `porukka coord drift` shows where a checkout's actual changes left the declared paths; a `handoff` offer carries those undeclared paths.
- **Local collab status:** `running`, `waiting`, `paused`, `conflicted`, `ready_for_integration`.
- **Recovery:** `live`, `released`, `stale_heartbeat`, `missing_checkout`.
- **GitHub:** `check` / `check-all` probe PRs live (`gh pr list --head`). That overlay is not a merge gate. `--repo` / `--owner` filters are optional; probes still honour `PORUKKA_ALLOWED_OWNERS`.
- **`add` / `remove`:** do not persist. Register or unregister a checkout instead.
- Same-host SQLite is not cross-host coordination. Task tracking follows the operator; no tracker is required by the product.

See [`docs/watchlist-schema.md`](docs/watchlist-schema.md).

### CI taxonomy (Class A / B / C)

When monitoring PR checks, classify each row from `gh pr checks --json name,state,bucket,workflow,link` (and `statusCheckRollup` when `ACTION_REQUIRED` is needed) using [`docs/ci-taxonomy.md`](docs/ci-taxonomy.md) or `porukka --json ci classify`. Summary:

| Class | Meaning | Do | Do not |
| --- | --- | --- | --- |
| **A** | GitHub Actions / Azure build-test | Fix source; **one** `gh run rerun` on flake | Empty “kick CI” commits |
| **B** | Codacy (and similar quality gates) | Fix real file+line findings; residual human gate on `ACTION_REQUIRED` | Empty pushes to wake the dashboard |
| **C** | Kilo, CodeRabbit, Gitar, unknown bots | Report residual (`class_c:kilo_pending`, …); continue Class A | Empty retrigger commits |

`skipping` is non-blocking and is **not** a performed pass (skip-only is `unknown`, not `pass`). `pending` means continue other work without rerun spam. **Prefer a real fix or `gh run rerun` over noise commits.** Residual codes belong in watchlist notes and the final report.

`porukka --json ci classify` emits a compact `data.collaboration` object (`ci_class`, observation counts, `residual_codes`, `blocks_unrelated_workers: false`). Copy that into existing RM-139 / RM-127 status views. Do **not** write `watched.json`, a second store, or a lease row for CI. An externally blocked service must not freeze unrelated workers.

Requiredness is **not** the Class A/B/C letter and is **not** inferred from a provider name. Pass `isRequired` from GraphQL when available. Count `required_failure` separately from advisory findings, pending results, `ACTION_REQUIRED` external-access/configuration problems, and unknown requiredness. Unknown is a report, not a porukka merge gate and not a pass. Do not disable checks, fabricate success, or empty-commit to retrigger a bot.

### Platform-neutral worker prompt template

Give each worker the task, owned files, checkout, branch, tests, dependencies and integration owner. A compact prompt is enough:

```text
Work only in your assigned checkout and scope; preserve existing WIP.
Coordinate overlap and handoffs. Integrate compatible peer commits locally.
Keep direct local mutations bound to the intended branch; never bare-force-push.
Use focused tests, and report observed results and residuals truthfully.
Publish checkpoints when authorized; distinguish them from reviewed readiness.
Identify your agent and use the real pushed SHA when reporting a pushed fix.
```

### Timeouts and hang recovery

Long-running supervised commands use `porukka supervisor run` with the named policy in [`docs/timeout-policy.md`](docs/timeout-policy.md). A timeout is a recovery and handoff event: the supervisor contains the child (hard/idle/lost-child/permit-wait) and never retries, merges, bare-force-pushes, deletes a harness checkout, or invents a SHA. Harness re-dispatch is capped by `RedispatchBudget` / `max_redispatch_per_item` (default 1). Timeout residuals do not increment `fix_count`.

### Optional helpers

Use registration/status for shared ownership visibility, supervision for bounded execution, and git/gh helpers for their documented local integrity and repository-target checks. Host-native tools remain valid. Scripts and opaque API payloads are not recursively inspected. See [`AGENTS.md`](AGENTS.md#enforcement-layers).

## Coordination quick reference

`porukka coord` subcommands share same-host claims and messages on `leases.db`; captured JSON envelopes live under `docs/examples/` (`coord-announce.json`, `coord-drift.json`, `coord-handoff.json`).

- `porukka coord announce <owner> <repo> <job> --agent <id> --session <id> --intent <text> --path <p>...` - claim a job, declare paths, and receive advisory overlaps (`docs/examples/coord-announce.json`).
- `porukka coord show <owner> <repo> <job>` - print one job's claim: owning agent, session, branch, `declared_paths`, `allocation_state`, and `owner_generation`.
- `porukka coord list` - list the live claims in the shared store for owners in `PORUKKA_ALLOWED_OWNERS` (an empty allowlist is rejected); use it before announcing to see who already holds which paths.
- `porukka coord inbox <owner> <repo> <job>` - read the intent, overlap, help, dependency, handoff, and ack messages visible to a job; without `--to-job`, a handoff for job X is addressed to `to_job` X, so read the inbox of the job being transferred, or ask the offerer to pass `--to-job <your-job>`.
- `porukka coord drift <owner> <repo> <job>` - compare `declared_paths` with `changed_paths` since the claim's `start_commit` (committed and uncommitted); `undeclared_paths` and `untouched_declared_paths` show where the declaration was wrong (`docs/examples/coord-drift.json`).
- `porukka coord send <owner> <repo> <job> --agent <id> --kind intent|dependency|blocker|help|overlap|ack --body <text> [--to-owner/--to-repo/--to-job/--to-agent ...] [--path <p>...]` - send a peer message; omit the `--to-*` flags to broadcast.
- `porukka coord ack <owner> <repo> <job> --id <msg> --agent <id> [--session <id>]` - acknowledge a message. Acking a handoff with the transferred job as the positional `<job>` moves ownership to you and bumps `owner_generation`; a second ack of the same id is rejected (`ok: false`, `LEASE_STORE_FAILED`).
- `porukka coord pause <owner> <repo> <job> --agent <id> --body <text>` - mark the owner paused and emit a `help` message without deleting WIP; the checkout and branch stay as they are.
- `porukka coord handoff <owner> <repo> <job> --agent <id> --to-agent <id> [--to-job <receiver-job>] --generation <n> --body <text>` - offer a generation-bound handoff; `--to-job` puts the offer in the receiver's own job inbox, and the receiver still acks with the transferred job as the positional `<job>`; when the checkout can be inspected, its `paths` carry the current `undeclared_paths` from drift, and when inspection fails `paths` is empty. Ownership moves only when the receiver acks (`docs/examples/coord-handoff.json`).
