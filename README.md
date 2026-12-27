# Porukka

**Can a team of small local models solve more tasks correctly than one generalist on the same consumer GPU budget?** Porukka tests when specialization and collaboration improve independently verified results. Matching the budget lets the experiments account for the cost of an extra reviewer, retries, and failed attempts.

Today the Rust CLI tracks checkout ownership, messages, handoffs, and collaboration status on one machine. It also provides bounded process supervision. The [two-worker dogfood exercise](docs/experiments/2026-10-25-dogfood-two-workers.md) demonstrated coordination between harness-managed workers. Model qualification and comparative performance remain open research questions.

## First study

The planned [E4 pilot](https://github.com/rmems/porukka/issues/249) starts with one Python patch. The programmer reviews it, a fresh instance of the same model reviews it, and a different model reviews it, each with the same tools, time, and revision allowance. Independent hidden tests score the resulting repairs. The initial same-family Qwen pair runs sequentially on a 16 GB GPU target to exercise handoff, verification, and recovery. Specialization requires a separate controlled comparison.

The [research plan and qualification guide](docs/research.md) lists the nine candidate models and explains how to pin model artifacts, check runtime compatibility and usage rights, and record measured results. The [public roadmap](https://github.com/rmems/porukka/issues/246) tracks experiment dependencies and qualification gates.

## Install

Use Git and the Rust toolchain pinned in the repository. GitHub helper commands also require an authenticated GitHub CLI.

```bash
git clone https://github.com/rmems/porukka.git
cd porukka
cargo install --locked --path crates/porukka --bin porukka
porukka --help
```

See [upgrading from Writ](docs/install.md#upgrading-from-writ) for compatibility with existing scripts, hooks, and data.

## Quick start

From the clone, pick an unused branch, checkout path, and job name. Create a checkout, register it, and inspect its lease.

```bash
git worktree add -b demo/repair ../porukka-repair origin/main
porukka --json worktree register ../porukka-repair --job repair
porukka --json status
```

At the end of the assignment, run `porukka worktree unregister ../porukka-repair`. The lease is released and the checkout and its files stay in place.

## Architecture

The harness schedules work, creates and isolates workers and checkouts, serves models, and controls execution permissions. The `porukka` CLI calls `porukka-core` for coordination, local integrity checks, and bounded process supervision. One same-host SQLite store holds lease and collaboration state. GitHub controls remote access, reviews, required checks, and merges. See [ADR 0001](docs/adr/0001-rust-only-v1-runtime-and-babysit-pr-boundary.md).

## Documentation

- [CLI contract](docs/cli-contract.md) and [example responses](docs/examples/) for commands, JSON, and compatibility.
- [Safety model](docs/safety-model.md) and [supervision policy](docs/timeout-policy.md) for integrity checks and recovery.
- [Installation and migration](docs/install.md) for runtime paths, optional hooks, and skill setup.
- [Agent guidance](AGENTS.md), [portable skill](SKILL.md), and [review checklist](REVIEW.md) for contributing. See [CONTRIBUTING.md](CONTRIBUTING.md) for issue templates and labels.

## License

Licensed under the [Apache License 2.0](LICENSE).
