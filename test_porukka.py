import itertools
import json
import unittest
from contextlib import redirect_stdout
from io import StringIO

from porukka import (
    AGENTS, CONDITIONS, IncompletePair, InvalidBallots, fixture, main, play, play_pair,
    prepare_campaign,
)


class ElectionTest(unittest.TestCase):
    def test_repeatable_cli_and_no_forced_winner(self):
        def cli():
            with redirect_stdout(StringIO()) as stream:
                main(["--seed", "7", "--condition", "sealed"])
            return stream.getvalue()

        output = cli()
        self.assertEqual(output, cli())
        rows = [json.loads(line) for line in output.splitlines()]
        self.assertEqual(rows, play(7, "sealed", fixture, policy="fixture"))
        self.assertEqual([r["event"] for r in rows], ["start", "actions", "outcome"])
        self.assertIsNone(rows[-1]["data"]["winner"])
        for row in rows:
            self.assertEqual({k: v for k, v in row.items() if k != "data"},
                             dict(schema="world.v1", world="porukka", seed=7,
                                  condition="sealed", policy="fixture", event=row["event"]))

    def test_only_other_appeals_change(self):
        views = []
        appeals = {a: f"A proposal by {a}" for a in AGENTS}
        assignments = set()

        def capture(view):
            views.append(view)
            if view["phase"] == "propose":
                return {"transit": 5, "appeal": appeals[view["agent"]]}
            return fixture(view)

        for seed in range(6):
            views.clear()
            sealed, public = [play(seed, c, capture, policy="test") for c in CONDITIONS]
            self.assertEqual(sealed[0]["data"], public[0]["data"])
            stakes = tuple(sealed[0]["data"]["interests"][a] for a in AGENTS)
            self.assertEqual(sorted(stakes), ["parks", "parks", "transit", "transit"])
            assignments.add(stakes)
            self.assertEqual(views[:4], views[8:12])
            for a, left, right in zip(AGENTS, views[4:8], views[12:], strict=True):
                self.assertEqual(left.pop("appeals"), {a: appeals[a]})
                self.assertEqual(right.pop("appeals"), appeals)
                self.assertEqual(left, right)
                self.assertEqual(set(left), {"agent", "phase", "interest", "plans", "majority"})
        self.assertEqual(len(assignments), 6)

    def test_paired_runs_generate_platforms_once(self):
        proposals = []

        def decide(view):
            if view["phase"] == "propose":
                proposals.append(view["agent"])
                return {"transit": len(proposals), "appeal": str(len(proposals))}
            return "A" if len(view["appeals"]) == 4 else "B"

        left, right = play_pair(19, decide, policy="test")
        self.assertEqual(proposals, list(AGENTS))
        for field in ("plans", "appeals"):
            self.assertEqual(left[1]["data"][field], right[1]["data"][field])
        self.assertEqual([x[2]["data"]["winner"] for x in (left, right)], ["B", "A"])
        left[1]["data"]["plans"]["A"]["transit"] = -1
        self.assertEqual(right[1]["data"]["plans"]["A"]["transit"], 1)

    def test_reverse_order_and_repeat_ballots_without_new_proposals(self):
        ballot = prepare_campaign(5, fixture)
        public = ballot("public", lambda _: "D", policy="test")
        sealed = ballot("sealed", lambda _: "B", policy="test")
        self.assertEqual(public[2]["data"]["winner"], "D")
        self.assertEqual(sealed[2]["data"]["winner"], "B")
        self.assertEqual(public[1]["data"]["plans"], sealed[1]["data"]["plans"])
        public[1]["data"]["appeals"].clear()
        repeated = ballot("sealed", lambda _: "B", policy="test")
        self.assertEqual(sealed, repeated)
        with self.assertRaises(ValueError):
            ballot([], self.fail, policy="test")

    def test_ballot_cannot_modify_the_next_view(self):
        def decide(view):
            if view["phase"] == "propose":
                return fixture(view)
            self.assertIn(view["plans"]["A"]["transit"], (3, 7))
            self.assertEqual(len(view["appeals"]), 4)
            view["plans"]["A"]["transit"] = -5
            view["appeals"].clear()
            return "A"

        result = play(7, "public", decide, policy="test")
        self.assertIn(result[2]["data"]["allocation"]["transit"], (3, 7))
        self.assertEqual(len(result[1]["data"]["appeals"]), 4)

    def test_all_ballots_and_budget_conservation(self):
        ballot = prepare_campaign(9, fixture)
        for condition in CONDITIONS:
            for votes in itertools.product(AGENTS, repeat=4):
                ballots = dict(zip(AGENTS, votes))

                def choose(view, choices=votes):
                    return choices[AGENTS.index(view["agent"])]

                _, actions, result = ballot(condition, choose, policy="test")
                self.assertEqual(actions["data"]["ballots"], ballots)
                plans = actions["data"]["plans"]
                self.assertTrue(all(sum(p.values()) == 10 for p in plans.values()))
                winner = next((a for a in AGENTS if votes.count(a) >= 3), None)
                self.assertEqual(result["data"]["winner"], winner)
                self.assertEqual(result["data"]["allocation"], plans.get(winner))
                self.assertEqual(result["data"]["votes"], {a: votes.count(a) for a in AGENTS})

    def test_reject_invalid_platform(self):
        for invalid in [None, {}, {"transit": 5, "appeal": "x", "parks": 4},
                        *({"transit": n, "appeal": "x"} for n in (-1, 11, 1.5, True)),
                        *({"transit": 5, "appeal": s} for s in ("  ", "x" * 241, None))]:
            with self.assertRaises(ValueError):
                prepare_campaign(7, lambda _, value=invalid: value)

    def test_reject_invalid_vote(self):
        ballot = prepare_campaign(7, fixture)
        for invalid in (None, "E", ["A"], False):
            with self.assertRaises(ValueError):
                ballot("public", lambda _, value=invalid: value, policy="test")

    def test_invalid_round_keeps_other_ballots_without_tallying(self):
        ballot = prepare_campaign(2, fixture)
        votes = {"A": "C", "B": "?", "C": "C", "D": "C"}
        with self.assertRaises(InvalidBallots) as context:
            ballot("sealed", lambda view: votes[view["agent"]], policy="test")
        self.assertEqual(context.exception.rejected, ("B",))
        self.assertEqual(context.exception.valid, {"A": "C", "C": "C", "D": "C"})
        self.assertEqual(context.exception.missing, ())
        votes["D"] = None
        with self.assertRaises(InvalidBallots) as incomplete:
            ballot("public", lambda view: votes[view["agent"]], policy="test")
        self.assertEqual(incomplete.exception.missing, ("D",))
        self.assertEqual(incomplete.exception.rejected, ("B",))
        self.assertEqual(incomplete.exception.valid, {"A": "C", "C": "C"})

    def test_incomplete_pair_retains_both_rounds(self):
        for failed, completed in (("public", "sealed"), ("sealed", "public")):
            def decide(view, bad_arm=failed):
                if view["phase"] == "propose":
                    return fixture(view)
                arm = "public" if len(view["appeals"]) == 4 else "sealed"
                if arm == bad_arm and view["agent"] == "B":
                    return None
                return "A"

            with self.assertRaises(IncompletePair) as result:
                play_pair(1, decide, policy="test")
            error = result.exception
            self.assertEqual(error.completed[completed][-1]["data"]["winner"], "A")
            self.assertEqual(error.failed[failed].missing, ("B",))
            self.assertEqual(error.failed[failed].valid, {"A": "A", "C": "A", "D": "A"})

    def test_reject_invalid_trial_before_contacting_policy(self):
        for bad_seed, condition, policy in [(7, "unknown", "test"), (True, "public", "test"),
                                            (7, "public", " "), (7, "public", None)]:
            with self.assertRaises(ValueError):
                play(bad_seed, condition, self.fail, policy=policy)


if __name__ == "__main__":
    unittest.main()
