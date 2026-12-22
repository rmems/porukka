# Porukka research plan

Can independently trained specialists solve more tasks correctly than a single generalist under the same consumer GPU budget? A comparison is useful only if it can also show when collaboration hurts. The [research epic](https://github.com/rmems/porukka/issues/246) defines the studies. [Linear](https://linear.app/rpd-34/issue/RM-2657) tracks their dependencies.

## What exists today

The Rust CLI records which worker owns a checkout, exchanges messages and hands work to a successor through a single SQLite store. The [two-worker exercise](experiments/2026-10-25-dogfood-two-workers.md) demonstrated coordination. It measured neither model quality nor the advantage of a team. The experiments below are planned.

## First experiment: can another reviewer catch a missed bug?

Consider a Python function that must return the two highest **distinct** scores. A patch that sorts and takes the first two passes on `[5, 4, 3]` but returns `[5, 5]` on `[5, 5, 4]`. A tester can submit that input and the expected `[5, 4]`. An independent checker runs the input against both a trusted reference and the exact patch. A wrong expectation cannot count against a correct patch.

1. Define [worker identities](https://github.com/rmems/porukka/issues/247) and the [experiment and handoff contract](https://github.com/rmems/porukka/issues/248) in parallel. Record model revision, role, runtime, quantization and prompt separately from verified proficiency and tool access. Freeze the task split, budget, seed, stopping rule, evaluation criteria and artifact hashes before running.
2. Build the [independent verifier](https://github.com/rmems/porukka/issues/252). Start with deterministic fixtures, including SQL data repair and failed handoffs. Keep hidden tests outside worker inputs. Reject stale revisions and record unavailable checks separately from failures.
3. Run the [E4 pilot](https://github.com/rmems/porukka/issues/249) with existing local transformer configurations. Reuse the same initial patch for self-review, a fresh instance of the same model and a different tester. Match tools, time and review and revision allowances. Report the cheaper one-pass baseline separately.
4. Save enough evidence to replay a successful repair, a failed repair and recovery when a worker is unavailable. Run workers sequentially first. Measure peak memory on the actual device before claiming fit. A 16 GB RTX 5080 is a candidate target.

## What to test next

| Study | Comparison |
| --- | --- |
| [Restricted communication, E6](https://github.com/rmems/porukka/issues/261) | Reuse E4 patches. Run the reviewer even when no feedback is delivered. Compare zero, 32 tokens, 128 tokens and a bounded full report with routing fixed. Test selective shared recall separately. |
| [Routing](https://github.com/rmems/porukka/issues/250) and [specialization](https://github.com/rmems/porukka/issues/253) | Compare rules with a small classifier trained on verified outcomes. Compare a SQL specialist against its base and prompted versions before repeating for Python. |
| Scientific discovery | Predict [hidden laws](https://github.com/rmems/porukka/issues/260), infer [simulated neuron dynamics](https://github.com/rmems/porukka/issues/263) and test [mathematical conjectures](https://github.com/rmems/porukka/issues/262) with independent checks. |
| [Temporal controllers, E7](https://github.com/rmems/porukka/issues/255) | Compare rules, static and history-aware neural networks, GRUs, spiking and hybrid controllers with frozen workers and identical budgets. Test resets and shuffled histories. |
| [Autonomous network engineering, E5](https://github.com/rmems/porukka/issues/259) | Compare human, solo and team designs for a paddle-game policy under matched search and training limits. Score frozen policies on unseen scenarios. |

## Evidence and responsibilities

Record failures, retries and review costs from the first pilot. For the [held-out benchmark](https://github.com/rmems/porukka/issues/257), group related tasks by source and family to avoid leakage. Report paired wins, ties, losses, regressions, false acceptances, missing results, cost per verified success, latency, peak memory and uncertainty. Preserve null results. Pilot fixtures cannot establish a performance claim.

Porukka owns coordination, task and result contracts, and [replayable evidence](https://github.com/rmems/porukka/issues/256). The harness owns scheduling, model serving, checkouts, permissions and [hard resource limits](https://github.com/rmems/porukka/issues/251). A router may recommend a worker, abstain or suggest escalation. [Cloud delegation](https://github.com/rmems/porukka/issues/254) requires explicit opt-in. A recommendation cannot grant authority or spend money.

Agoge-Forger handles training. Synthetic Factory generates verified examples, Dataset Refinery handles data preparation and Operation Prometheus ingests trajectories. Peira independently evaluates held-out tasks. Keep private traces and hidden evaluation inputs out of shared evidence. See [ADR 0001](adr/0001-rust-only-v1-runtime-and-babysit-pr-boundary.md) for runtime ownership.
