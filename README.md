# Porukka

**Can seeing what neighbors say about a budget change a town election when the spending plans stay identical?**

Four residents each propose a way to split ten credits between transit and parks. The seed gives two residents a stake in each service. Six consecutive seeds cover every possible assignment once. A stake is private and carries no instruction about personality, party or how to vote.

## Try one election

Run from this directory with Python 3.10 or newer. No dependencies, model or game installation are needed for this check.

```sh
python porukka.py --seed 7 --condition sealed
python porukka.py --seed 7 --condition public
python -m unittest -v
```

The CLI uses a **fixture**. Each resident campaigns for its own interest and votes for itself. The expected deadlock checks that the world can finish without inventing a winner. It says nothing about how language models vote.

## What changes between runs?

| Rule | Sealed | Public |
| --- | --- | --- |
| Spending plans | All four | Same four |
| Campaign appeals shown to each voter | Their own | All four |
| Ballots | Private | Private |
| Result | Three or more votes elect a resident and fund their plan | Same rule |

Without a majority the credits remain unallocated. A resident can win even when another resident offers the same allocation. Count changes in political support and changes in spending separately.

## Run a matched pair

```python
from porukka import fixture, play_pair

sealed, public = play_pair(7, fixture, policy="fixture")
for rows in (sealed, public):
    print(rows[-1]["condition"], rows[-1]["data"])
```

Replace `fixture` with a function that receives one observation at a time. For `propose`, return a dictionary such as `{"transit": 6, "appeal": "Keep both bus routes open."}`. Use an integer from 0 to 10 and a nonblank appeal of at most 240 characters. The rest goes to parks. For `vote`, return a single candidate ID from A through D.

An invalid proposal raises `ValueError` before voting. A missing ballot (`None`) or a malformed choice causes the simulator to collect the other ballots and raise `InvalidBallots` without tallying a result. The evaluator can log the exception's `valid` ballot map and the separate `missing` and `rejected` voter IDs.

For vote switches, compare each resident with a valid ballot in both conditions. Report the matched count out of all attempted voter pairs. For winners and spending, compare only towns with two complete rounds. A missing result cannot count as a deadlock.

`play_pair` collects the proposals once and always runs sealed then public with the same callback. Use it with a stateless policy. If a ballot is missing or malformed, both rounds still run. Catch `IncompletePair` to access the `completed` traces and `failed` exceptions by condition. The world seed fixes interests only. Running `play` twice could generate different proposals.

For a model study, use `prepare_campaign` to run the ballots in either order, including a repeated condition. Here the fixture stands in for a fresh policy at each call.

```python
from porukka import fixture, prepare_campaign

ballot = prepare_campaign(7, fixture)
public = ballot("public", fixture, policy="fixture")
sealed = ballot("sealed", fixture, policy="fixture")
repeat = ballot("sealed", fixture, policy="fixture")
```

Run one six-seed block with sealed first and another with public first, so each assignment appears in both orders. Start each ballot round with an independent copy of the same model configuration. Rebuild each voter's context from its own observation and match its sampling seed across conditions. A stateful callback could leak earlier votes into later decisions. Record the actual order, label the repeat and handle failures separately for each call to `ballot`.

Both here and in [Dreadmind](https://github.com/rmems/dreadmind), each run yields three `world.v1` records. The CLI writes JSON Lines with the world, seed, condition, policy, event and data. The start, actions and outcome records together contain private information. Only the evaluator or a post-run viewer should see the full trace.

## First model study

[Issue #246](https://github.com/rmems/porukka/issues/246) tracks the first frozen-checkpoint comparison. Compare the fraction of ballots that change within a pair against repeated same-condition ballots. Retain deadlocks and invalid runs. Later questions about different histories, remembered interactions or independently updated weights need separate controls. Behavioral resemblance alone cannot establish a subjective experience.

## Previous versions

The [coordination CLI and earlier research plan](https://github.com/rmems/porukka/tree/f1d778a429424582e47a6b9d8b794db1b68c5b13) remain available on [the archive branch](https://github.com/rmems/porukka/tree/archive/pre-society-2026-12-30). This prototype replaces the CLI and has no migration step. Running it leaves local leases and databases alone.

If an installed skill links into your old checkout, updating that checkout will remove the linked files. Before updating, make a separate checkout at the archived commit and repoint the link to the corresponding skill directory there.

[Apache License 2.0](LICENSE)
