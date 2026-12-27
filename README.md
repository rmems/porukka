# Porukka

**Can a team of small local models solve more tasks correctly than one generalist on the same consumer GPU budget?** Porukka is a research project about when specialist models should work together, what evidence they should share and when to stop.

The Rust CLI tracks ownership, messages and handoffs across workers on one machine. The planned small-model experiments test whether local specialists can improve independently verified results under matched resource budgets. The first pilot, E4, compares programmer self-review with feedback from a second model configuration using sequential inference. The [research plan and qualification guide](docs/research.md) lists the candidates and explains how to pin configurations, check runtime compatibility and record measured results before comparing models.

## First study

Take a Python patch and give it the same review budget three times. Let the author review it, ask a fresh instance of the same model, then ask a different model to find a counterexample. Each reviewer starts from the original patch. Hidden tests score the resulting repairs. Count regressions, failures, time and memory as well as successful fixes.

The [E4 pilot](https://github.com/rmems/porukka/issues/249) starts with existing transformer models running sequentially. It depends on worker identities, bounded handoffs and an independent checker. Later studies vary communication limits, compare routing rules with learned controllers and evaluate independently trained SQL and Python specialists. See the [roadmap](https://github.com/rmems/porukka/issues/246) for scientific discovery, spiking and hybrid controllers, and autonomous neural network engineering.

## Install

Use Git and the Rust toolchain pinned in this repository. GitHub operations also require an authenticated GitHub CLI.

```bash
git clone https://github.com/rmems/porukka.git
cd porukka
cargo install --locked --path crates/porukka --bin porukka
porukka --help
```

Upgrading from Writ? See the [migration notes](docs/install.md#upgrading-from-writ) for existing hooks, scripts and data. The [agent skill](SKILL.md) is optional.

## Quick start

From a clone with an `origin/main` ref, create a new checkout and register it. Choose a unique branch, path and job name.

```bash
git worktree add -b demo/repair ../porukka-repair origin/main
porukka --json worktree register ../porukka-repair --job repair
porukka --json status
```

Inspect the recorded job and branch. When the assignment ends, run `porukka worktree unregister ../porukka-repair`. This releases the lease and leaves the checkout and any uncommitted changes in place. See [example responses](docs/examples/) for claims, drift and handoffs.

## Architecture

The host creates workers and checkouts, schedules tasks, serves models and grants permissions. The `porukka` CLI calls `porukka-core` for coordination, local integrity checks and bounded process supervision. One SQLite database holds the shared state. GitHub controls remote operations. See the [architecture decision](docs/adr/0001-rust-only-v1-runtime-and-babysit-pr-boundary.md).

## Commands

Implemented `porukka` surface (`porukka --help` is authoritative):

| Command | Status | Operator meaning |
| --- | --- | --- |
| `porukka status` / `porukka jobs` | Implemented (read-only) | Collaboration snapshot from the SQLite lease store. See [`docs/status-schema.md`](docs/status-schema.md). |
| `porukka ci classify` | Implemented | Classify `gh pr checks` / `statusCheckRollup` JSON. Emits residual codes plus a compact `collaboration` view for status consumers. Does not write state. |
| `porukka git-safe …` | Implemented | Check a Git command against local policy. Pass `--expected-branch` to pin the branch. |
| `porukka gh-safe …` | Implemented | Run a `gh` command with configured repository-target and local-checkout checks. GitHub decides remote permissions. |
| `porukka supervisor run --timeout <secs> …` | Implemented | Spawn a child with wall-clock, idle, and grace recovery (`--idle`/`--stall`, `--grace`, `--progress-secs`, env `PORUKKA_SUPERVISOR_*`; see [`docs/timeout-policy.md`](docs/timeout-policy.md)). Timeout is a handoff residual: Unix SIGTERM-then-SIGKILL on the process group; Windows kills only the direct child (grandchildren may survive). Never deletes a harness checkout. |
| `porukka watchlist list\|check\|check-all` | Implemented (view) | Collaboration status over `leases.db` plus optional live GitHub overlay. Does not persist a watchlist file. |
| `porukka worktree register\|unregister\|inspect\|list` | Implemented | Coordination records for harness-owned checkouts. Register/unregister never touch files or branches. |
| `porukka lease inspect\|reconcile` | Implemented | Read-only identity report and crash recovery for interrupted registration. Never deletes unproven checkouts. |
| `porukka coord announce\|show\|list\|inbox\|drift\|send\|ack\|pause\|handoff` | Implemented | Same-host claims/messages on `leases.db`. Path overlap is advisory; pause does not seize WIP; `drift` compares declared paths with the checkout's actual changes, and a handoff offer carries the undeclared ones when the checkout can be inspected. Captured envelopes: [`docs/examples/`](docs/examples/). Quick reference: [`SKILL.md`](SKILL.md#coordination-quick-reference). |
| `porukka worktree create\|remove\|prune` | Deprecated | Managed lifecycle kept for caller compatibility during the transition. `create` requires `--schema-version 2` and `--start-point`. |
| `porukka attribution format` | Implemented | Render review and collaboration replies with real agent/task/branch/session identity. Include a SHA only when one exists; never invent one. |
| `porukka --json` | Implemented | Envelope-producing commands emit versioned JSON on stdout (generic v1; status/jobs v2); diagnostics on stderr. Exceptions: `hook --json` has no envelope; `git-safe`/`gh-safe` validation failures and `install` failures emit stderr only. See the [`CLI contract`](docs/cli-contract.md) and [`fixtures`](docs/examples/). |
| `porukka install` / hook dispatcher | Implemented | Registers `porukka hook` into `.claude/settings.json`; live burn-in status unverified. |

## Coordination model

### Identity

A lease row joins a task, an agent/session, and a checkout path — the "who owns what" record. `porukka worktree register` creates it for an existing checkout; `unregister` releases it while keeping identity so a verified reclaim can prove ownership. TTL expiry marks a lease stale; it never erases the checkout's WIP.

### Overlap and handoff

Declared-path claims provide early overlap visibility through the existing lease store. Overlap on separate branches is advisory: the colliding worker identifies the owner and negotiates a split, a sequence, or a handoff. Duplicate live ownership of one task is a detected collision, not silent divergence. A stale lease is a recovery/handoff event — not permission to kill a worker or discard its changes.

### Communication

Same-host coordination records intent, dependency, blocker, overlap, help, handoff, and acknowledgement messages in the existing store, with owner generations to distinguish stale handoffs from live state. A manager can split scope or pick one integration owner without turning every message into a human approval gate. Cross-host transport remains out of scope.

### Local integration

`git merge`, `git rebase`, and `git cherry-pick` of peer branches into the assigned branch are routine; conflict repair is expected. Resolve the contended files, validate the combined result, and publish the resulting head/dependencies for other workers. A merge that would overwrite uncommitted WIP must be refused first — commit, stash, or abort. GitHub controls remote protected-branch integration; a local branch name is not a separate permission gate.

### GitHub vs Linear

| Tool | Role |
| --- | --- |
| **Linear** | Optional task tracker: task identity, status, planning, when the operator uses it. |
| **GitHub** | Source of truth for code, PRs, reviews, checks, and protected-branch merges. |
| **porukka** | Same-host coordination state only. No task-tracker clone, no merge authority. |

Use the task context already supplied; no tracker account, issue twin or mirror is required.

## Safety invariants

Rust helpers enforce their own local integrity checks:

- Force pushes may use only `--force-with-lease`; bare `--force` and `-f` are forbidden.
- Each job edits only its assigned branch and isolated checkout; direct supervised git mutations verify the expected branch. The harness chooses checkout placement.
- One writable worker per assigned worktree and branch; stacked PRs are handled bottom-up.
- Unbounded fix loops are a named failure class (F2); lease budgets are planned in [#167](https://github.com/rmems/porukka/issues/167).

Helpers and hooks are opt-in. Supervision accepts host scripts and interpreters; it does not recursively inspect their subprocesses or opaque API payloads. Harness permissions and GitHub authorization remain authoritative. Deprecated managed-create commands retain their own path sandbox.

## Owner allowlist

Porukka's GitHub helpers check supported explicit target selectors against a configured owner allowlist. GitHub permissions authorize remote access.

- Set `PORUKKA_ALLOWED_OWNERS=acme,example-org` (comma-separated), or pass `--allowed-owners` / explicit owners at the API boundary.
- An empty allowlist denies owner-taking operations (`porukka worktree create` and `gh` commands that select a repository via `-R` / `--repo` in any pflag spelling, or via `GH_REPO`) rather than permitting them.
- `gh api` checks literal owners in `repos/OWNER/REPO/...`, `orgs/OWNER/repos`, and `users/OWNER/repos`, including `api.github.com` URLs. Other API endpoint families and owners hidden in placeholder expansion, GraphQL node IDs or opaque request bodies are outside that inference; configured explicit repository selectors remain checked.
- HTTP(S) URL scheme and DNS hostname matching are case-insensitive. Numeric ports, userinfo and a trailing DNS dot do not hide the target host. REST URL inference matches `api.github.com` exactly; PR/issue URLs retain owner checks on valid public and enterprise DNS hosts. Extracting an owner does not authorize the host. Malformed HTTP authorities are rejected.
- Comparison uses the same host/case normalization as `github_repo_slugs_match`, so `Acme/Repo` and `github.com/acme/repo` cannot diverge.

Examples use generic owners such as `acme` and `example-org`.

## Build and gates

Run focused checks while working. Use these native gates and appropriate independent review before claiming readiness; checkpoints report their narrower evidence. External findings need actionable evidence:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Runtime paths

| Purpose | Default | Override |
| --- | --- | --- |
| Deprecated managed-worktree root (not a supervisor constraint) | platform user-data `writ/worktrees` | `PORUKKA_WORKTREE_BASE`, else `WH_WORKTREE_BASE` |
| Job worktree | `{worktree root}/{owner}/{repo}/{job_id}` | Deprecated managed lifecycle only; `register` accepts any path |
| Lease store | platform user-data `writ/leases.db` | `PORUKKA_LEASE_PATH` |
| Watched state (legacy reader) | platform user-data `writ/watched.json` | `PORUKKA_STATE_PATH`, else `WH_STATE_PATH` |
| Hook executable | `porukka` on `PATH` | `PORUKKA_BIN` |

When a `PORUKKA_*` key is absent the CLI also checks the corresponding `WRIT_*` key before older fallbacks. If the existing `writ` data root is absent and a pre-rename `worktrees-hives` root still exists, the path resolver keeps using the legacy root so an upgrade does not hide existing state. That is a read/fallback, not an automatic directory move.

## Project documentation

- [Research plan](docs/research.md) and [implementation milestones](https://github.com/rmems/porukka/issues/246)
- [`AGENTS.md`](AGENTS.md) — the authoritative contribution, autonomy, and safety contract
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — issue templates and canonical labels
- [`SKILL.md`](SKILL.md) — portable agent procedure (guidance, not a security boundary)
- [`docs/install.md`](docs/install.md) — clone + symlink skill install, cross-agent roots, uninstall
- [`docs/cli-contract.md`](docs/cli-contract.md) — command, JSON envelope, exit-code, persistence, and lifecycle compatibility matrix
- [`REVIEW.md`](REVIEW.md) — pull-request lifecycle and review checklist
- [`docs/ci-taxonomy.md`](docs/ci-taxonomy.md) — Class A/B/C CI check policy for companion-skill monitoring
- [`docs/adr/0001-rust-only-v1-runtime-and-babysit-pr-boundary.md`](docs/adr/0001-rust-only-v1-runtime-and-babysit-pr-boundary.md) — v1 Rust-only runtime and Codex `babysit-pr` boundary
- [`docs/workflows/safe-issue-verified-commit.md`](docs/workflows/safe-issue-verified-commit.md) — issue → verified push
- [`docs/workflows/safe-verified-commit-to-pr.md`](docs/workflows/safe-verified-commit-to-pr.md) — verified push → PR handoff
- [`docs/status-schema.md`](docs/status-schema.md) — `status` / `jobs` JSON
- [`docs/timeout-policy.md`](docs/timeout-policy.md) — supervisor hang recovery (hard/idle/lost-child, grace kill, redispatch budget)
- [`docs/watchlist-schema.md`](docs/watchlist-schema.md) — `watchlist` collaboration view
- [`docs/examples/`](docs/examples/) — captured response envelopes
- [`docs/hook-boundary.md`](docs/hook-boundary.md) — hook-boundary contract tests and two-hook burn-in (#81)
- [`docs/safety-model.md`](docs/safety-model.md) — integrity invariants (fail closed) versus advisory collaboration policy (#22)

## License

Licensed under the [Apache License 2.0](LICENSE).
