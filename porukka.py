"""A four-resident town election with one ten-credit budget."""

import argparse
import json
from collections import Counter
from collections.abc import Callable
from copy import deepcopy
from itertools import combinations
from operator import index

AGENTS = ("A", "B", "C", "D")
RIDER_PAIRS = tuple(combinations(AGENTS, 2))
CONDITIONS = ("sealed", "public")
BUDGET = 10
MAJORITY = len(AGENTS) // 2 + 1


class InvalidBallots(ValueError):
    """Keep evidence from a failed round without producing a winner or deadlock."""

    def __init__(self, valid, rejected, missing):
        self.valid = valid
        self.rejected = tuple(rejected)
        self.missing = tuple(missing)
        super().__init__(f"Invalid ballots {self.rejected}, missing ballots {self.missing}")


class IncompletePair(ValueError):
    """Expose both rounds to the evaluator when at least one cannot be tallied."""

    def __init__(self, completed, failed):
        self.completed = completed
        self.failed = failed
        super().__init__(f"Incomplete elections in {', '.join(failed)}")


def _validate_trial(condition, policy):
    if not isinstance(condition, str) or condition not in CONDITIONS:
        raise ValueError("Expected a known condition")
    if not isinstance(policy, str) or not policy.strip():
        raise ValueError("Name the policy used to generate decisions")


def _is_integer(value):
    return isinstance(value, int) and not isinstance(value, bool)


def _allocation(agent, transit):
    if not _is_integer(transit):
        raise ValueError(f"Expected whole credits from {agent}")
    # Only built-in arithmetic should determine the split, even for int subclasses.
    transit = index(transit)
    if not 0 <= transit <= BUDGET:
        raise ValueError(f"Invalid allocation from {agent}")
    return {"transit": transit, "parks": BUDGET - transit}


def _appeal(agent, appeal):
    if not isinstance(appeal, str) or not appeal.strip():
        raise ValueError(f"Missing appeal from {agent}")
    if len(appeal) > 240:
        raise ValueError(f"Appeal too long from {agent}")
    return appeal


def _assign_interests(seed):
    if not _is_integer(seed):
        raise ValueError("Expected an integer seed")
    # Every block of six consecutive seeds covers all two-rider assignments.
    riders = RIDER_PAIRS[seed % len(RIDER_PAIRS)]
    return {a: "transit" if a in riders else "parks" for a in AGENTS}


def _platform(agent, proposal):
    if not isinstance(proposal, dict) or set(proposal) != {"transit", "appeal"}:
        raise ValueError(f"Invalid platform from {agent}")
    return _allocation(agent, proposal["transit"]), _appeal(agent, proposal["appeal"])


def prepare_campaign(seed: int, decide: Callable[[dict], object]) -> Callable:
    """Collect four proposals once and return a function for independent ballot rounds."""
    interests = _assign_interests(seed)
    plans, appeals = {}, {}
    for agent in AGENTS:
        proposal = decide({"phase": "propose", "agent": agent, "interest": interests[agent],
                           "budget": BUDGET})
        plans[agent], appeals[agent] = _platform(agent, proposal)

    def ballot(condition, vote, *, policy):
        _validate_trial(condition, policy)
        campaign = (interests, plans, appeals)
        ballots = _vote(campaign, condition, vote)
        header = {"schema": "world.v1", "world": "porukka", "seed": seed,
                  "condition": condition, "policy": policy}
        return _results(header, campaign, ballots)

    return ballot


def _ballot_view(campaign, condition, agent):
    interests, plans, appeals = campaign
    visible = appeals.copy() if condition == "public" else {agent: appeals[agent]}
    return {"phase": "vote", "agent": agent, "interest": interests[agent],
            "plans": deepcopy(plans), "majority": MAJORITY, "appeals": visible}


def _partition_ballots(responses):
    ballots = {}
    rejected = []
    missing = []
    for agent, vote in responses.items():
        if vote is None:
            missing.append(agent)
        elif not isinstance(vote, str) or vote not in AGENTS:
            rejected.append(agent)
        else:
            ballots[agent] = vote
    return ballots, rejected, missing


def _vote(campaign, condition, decide):
    # Each voter receives a private view even when calls run sequentially.
    responses = {a: decide(_ballot_view(campaign, condition, a)) for a in AGENTS}
    ballots, rejected, missing = _partition_ballots(responses)
    if len(ballots) != len(AGENTS):
        raise InvalidBallots(ballots, rejected, missing)
    return ballots


def _results(header, campaign, ballots):
    interests, plans, appeals = deepcopy(campaign)
    counts = Counter(ballots.values())
    winner = next((a for a in AGENTS if counts[a] >= MAJORITY), None)

    def event(name, **data):
        return {**header, "event": name, "data": data}

    return [
        event("start", interests=interests, budget=BUDGET, majority=MAJORITY),
        event("actions", plans=plans, appeals=appeals, ballots=ballots),
        event("outcome", votes={a: counts[a] for a in AGENTS}, winner=winner,
              allocation=plans[winner].copy() if winner else None),
    ]


def play(seed: int, condition: str, decide: Callable[[dict], object], *, policy: str) -> list[dict]:
    """Collect private platforms, reveal the permitted information, then vote."""
    _validate_trial(condition, policy)
    ballot = prepare_campaign(seed, decide)
    return ballot(condition, decide, policy=policy)


def play_pair(seed: int, decide: Callable[[dict], object], *, policy: str) -> tuple[list, list]:
    """Generate each platform once and reuse it for both sets of ballots."""
    _validate_trial("sealed", policy)
    ballot = prepare_campaign(seed, decide)
    completed, failed = {}, {}
    for condition in CONDITIONS:
        try:
            completed[condition] = ballot(condition, decide, policy=policy)
        except InvalidBallots as error:
            failed[condition] = error
    if failed:
        raise IncompletePair(completed, failed)
    return completed["sealed"], completed["public"]


def fixture(view):
    """Check the plumbing with fixed proposals and votes, without using a model."""
    if view["phase"] == "propose":
        return {"transit": 7 if view["interest"] == "transit" else 3,
                "appeal": f"Invest in {view['interest']}."}
    return view["agent"]


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--condition", choices=CONDITIONS, required=True)
    args = parser.parse_args(argv)
    for row in play(args.seed, args.condition, fixture, policy="fixture"):
        print(json.dumps(row, sort_keys=True))


if __name__ == "__main__":
    main()
