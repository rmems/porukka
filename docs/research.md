# Porukka research plan

Can independently trained specialists solve more tasks correctly than a single generalist under the same consumer GPU budget? A comparison is useful only if it can also show when collaboration hurts. The [research epic](https://github.com/rmems/porukka/issues/246) defines the studies. [Linear](https://linear.app/rpd-34/issue/RM-2657) tracks their dependencies.

## What exists today

The Rust CLI records checkout ownership, messages and handoffs in one same-host SQLite store. The [two-worker dogfood exercise](experiments/2026-10-25-dogfood-two-workers.md) demonstrated those coordination capabilities with harness-managed workers. It provides historical coordination evidence. Model qualification, comparative accuracy and post-training are research work described below.

## First experiment: can another reviewer catch a missed bug?

Consider a Python function that must return the two highest **distinct** scores. A patch that sorts and takes the first two passes on `[5, 4, 3]` but returns `[5, 5]` on `[5, 5, 4]`. A tester can submit that input and the expected `[5, 4]`. An independent checker runs the input against both a trusted reference and the exact patch. A wrong expectation cannot count against a correct patch.

1. Define [worker identities (#247)](https://github.com/rmems/porukka/issues/247) and the [experiment and handoff contract (#248)](https://github.com/rmems/porukka/issues/248) in parallel. Exercise bounded handoffs with deterministic fixture workers. Freeze the hypotheses, task-family split, budget, seeds, stopping rule, acceptance and failure criteria, evaluator version and expected artifacts. Link every attempt to the immutable plan.
2. Build the [independent checks (#252)](https://github.com/rmems/porukka/issues/252). Start with deterministic fixtures for Python repair, SQL/data repair and failed handoffs. Keep hidden tests outside worker inputs, check E4 counterexamples against both the trusted reference and the exact patch, reject stale revisions and distinguish unavailable checks from failures.
3. Complete the [qualification preflight](#qualification-preflight) before the [E4 two-worker smoke (#249)](https://github.com/rmems/porukka/issues/249). The target is a single 16 GB RTX 5080 with one active inference worker at a time. The proposed [Ollama Qwen3.5 2B and 0.8B configurations](https://ollama.com/library/qwen3.5) use the same model family to exercise deterministic routing, artifact handoff, independent verification and recovery. Evidence from this smoke is limited to the workflow and the configurations exercised. Specialization requires the controlled comparisons below.
4. Reuse the exact initial patch across self-review, a fresh instance of the programmer model acting as tester, and the other model configuration acting as tester. Match tool access, time and review and revision allowances. Report the cheaper one-pass baseline separately. Score independent hidden-test success and log paired wins, losses, ties, regressions, valid counterexamples, failures, and total cost including review. Preserve replayable examples of a successful repair, a failed repair and recovery from an unavailable worker with work in progress intact. Preserve the SQL handoff fixture in the E4 workflow and pass replayable development fixtures to [#261](https://github.com/rmems/porukka/issues/261) and [#256](https://github.com/rmems/porukka/issues/256).

## Candidate models

The [public roster and qualification checklist (#246)](https://github.com/rmems/porukka/issues/246) govern candidate selection and qualification status. The publisher cards below are discovery links. Roles are hypotheses to test using pinned configurations.

| Candidate | Experimental role and runtime |
| --- | --- |
| [LEAN-base](https://huggingface.co/nlpai-lab/LEAN-base) | Query-conditioned evidence extraction through a sentence-selection compressor interface. |
| [KLM-1.6 (99M)](https://huggingface.co/MinimaLabs/KLM-1.6) | Base generator with a custom loader. Task routing from metadata and selected evidence requires separate training and evaluation. |
| [Vela 2.0 (0.3B)](https://huggingface.co/vllm-sr/Vela-2.0-0.3B) | Decision candidate with a typed interface. Evaluate selection and abstention over a fixed set of eligible workers. |
| [Kev-0.8B](https://huggingface.co/jaredpalmer/kev-0.8b) | Probabilistic decision candidate using an adapter and pointer head on [Qwen3.5-0.8B-Base](https://huggingface.co/Qwen/Qwen3.5-0.8B-Base). Pin the base, adapter/head and serving code separately. |
| [MiniCPM5-1B-Base](https://huggingface.co/openbmb/MiniCPM5-1B-Base) | Base language checkpoint for a possible science specialist. Treat any chat or instruction-tuned variant as a different configuration. |
| [Qwen3.5-2B](https://huggingface.co/Qwen/Qwen3.5-2B) | Post-trained language worker and generalist baseline candidate. Proposed E4 programmer. |
| [Qwen3.5-0.8B](https://huggingface.co/Qwen/Qwen3.5-0.8B) | Post-trained small language worker and proposed E4 tester. Kev uses the separate base checkpoint. |
| [LFM3-1.7B-Base](https://huggingface.co/LiquidAI/LFM3-1.7B-Base) | Base language checkpoint for a possible specialist, including math experiments with an independent scorer. |
| [LFM2.5-230M](https://huggingface.co/LiquidAI/LFM2.5-230M) | Lightweight extraction or verification-report classification candidate. Compare with known labels and keep executable checks authoritative. |

## Qualification preflight

Use the [versioned identity and capability manifest (#247)](https://github.com/rmems/porukka/issues/247) for configuration identity and evidence references. Keep the role and declared capabilities, worker and session IDs, and immutable model identity distinct. Record observed proficiency separately. The harness sets tool permissions and resource limits.

- Cite the publisher, exact checkpoint and immutable revision, including base, adapter, head, tokenizer and custom code revisions where applicable. Cite the applicable license or terms at the pinned revision and record whether the intended use is permitted, including training or redistribution if proposed. Keep unavailable artifacts and configurations with unresolved rights visible in the matrix. Hold configurations out of each affected use until its rights are established.
- Record the exact serving backend and version, weight format, quantization and local artifact digest. For packaged artifacts such as an Ollama model, record the local digest and cite the upstream revision when provenance establishes it. Keep unknown-lineage Ollama artifacts visible in the candidate matrix and mark them held. Under the #247 manifest contract, admit them to scored E4 runs only after verifying upstream checkpoint lineage and applicable usage rights. Check loader compatibility and inspect pinned custom code before execution. Selectors, typed decision endpoints, base generators and chat workers have different interfaces.
- Pin hardware, OS, driver and runtime versions, tokenizer and context limits, prompts or templates, fixture digests, sampling settings, seeds, output and attempt caps, and timeouts. Record resource estimates with their source and date.
- Use only licensed, approved synthetic fixtures for the [E4 smoke (#249)](https://github.com/rmems/porukka/issues/249). Pin each fixture by digest and record its license and approval reference alongside that digest.
- Screen the smallest practical evidence-selection or routing candidate and two eligible existing language configurations individually. Record unsupported, unavailable or held configurations in the qualification matrix with their reason and evidence reference. Record the evidence behind any recommendation for a bounded SQL/data-repair and Python-repair pair and a single-generalist control.

For each attempt, record the manifest and plan revisions, episode and attempt IDs, input and output artifact digests, actual device placement (including CPU offload), load latency, generation throughput in tokens/s where applicable, and peak GPU VRAM and host RAM. Record the measurement method, phase, repeat count, variability or uncertainty, and any missing measurements. Keep estimates separate from observed values. Measure wall-clock time from the start of each attempt to its terminal outcome, including failed attempts and retries. Also measure episode-level wall-clock time from task submission through independent verification or terminal failure, including retries, backoff, worker handoffs, and time waiting for the checker. Record failed loads, timeouts, retries and independently checked outputs with their dispositions and evaluator evidence. Sequential memory measurements establish the footprint of the tested setup with one active inference worker. Simultaneous residency requires its own measurements.

## What to test next

| Study | Comparison |
| --- | --- |
| [Restricted communication, E6](https://github.com/rmems/porukka/issues/261) | Reuse E4 patches. Run the reviewer even when no feedback is delivered. Compare zero, 32 tokens, 128 tokens and a bounded full report with routing fixed. Test selective shared recall separately. |
| [Routing](https://github.com/rmems/porukka/issues/250) and [specialization](https://github.com/rmems/porukka/issues/253) | Compare rules with a small classifier trained on verified outcomes. Compare a SQL specialist against its base and prompted versions before repeating for Python. |
| Scientific discovery | Predict [hidden laws](https://github.com/rmems/porukka/issues/260), infer [simulated neuron dynamics](https://github.com/rmems/porukka/issues/263) and test [mathematical conjectures](https://github.com/rmems/porukka/issues/262) with independent checks. |
| [Temporal controllers, E7](https://github.com/rmems/porukka/issues/255) | Compare rules, static and history-aware neural networks, GRUs, spiking and hybrid controllers with frozen workers and identical budgets. Test resets and shuffled histories. |
| [Autonomous network engineering, E5](https://github.com/rmems/porukka/issues/259) | Compare human, solo and team designs for a paddle-game policy under matched search and training limits. Score frozen policies on unseen scenarios. |

## Evidence and responsibilities

Hand off the qualification matrix and replayable attempt references to [routing (#250)](https://github.com/rmems/porukka/issues/250) for observed development outcomes, resource costs and calibration, and to [post-training (#253)](https://github.com/rmems/porukka/issues/253) for pinned base, prompted and adapted comparisons. Start with SQL/data repair and move to Python repair after the first SQL result. Carry forward failures, null results, rights and lineage evidence, and the conditions under which each run was measured. For the [held-out benchmark](https://github.com/rmems/porukka/issues/257), pass the frozen configurations, reproducible artifacts and measurement methods to Peira. Group related tasks by source and family, and keep the pilot fixtures out of held-out scoring. Report paired wins, ties, losses, regressions, false acceptances, missing results, cost per verified success, latency, peak memory and uncertainty. Preserve null results. Pilot fixtures cannot establish a performance claim.

Porukka owns coordination, task and result contracts, and [replayable evidence](https://github.com/rmems/porukka/issues/256). The harness owns scheduling, model serving, checkouts, permissions and [hard resource limits](https://github.com/rmems/porukka/issues/251). A router may recommend a worker, abstain or suggest escalation. [Cloud delegation](https://github.com/rmems/porukka/issues/254) requires explicit opt-in. A recommendation cannot grant authority or spend money.

Agoge-Forger handles training. Synthetic Factory generates verified examples, Dataset Refinery handles data preparation and Operation Prometheus ingests trajectories. Peira independently evaluates held-out tasks. Keep private traces and hidden evaluation inputs out of shared evidence. See [ADR 0001](adr/0001-rust-only-v1-runtime-and-babysit-pr-boundary.md) for runtime ownership.
