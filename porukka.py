"""A four-resident town election with one ten-credit budget."""

import argparse
import json
import random
from collections import Counter
from collections.abc import Callable
from copy import deepcopy

AGENTS = ("A", "B", "C", "D")
CONDITIONS = ("sealed", "public")
BUDGET = 10
MAJORITY = len(AGENTS) // 2 + 1


def _validate_trial(condition, policy):
    if not isinstance(condition, str) or condition not in CONDITIONS:
        raise ValueError("Expected a known condition")
    if not isinstance(policy, str) or not policy.strip():
        raise ValueError("Name the policy used to generate decisions")


def _allocation(agent, transit):
    if isinstance(transit, bool) or not isinstance(transit, int):
        raise ValueError(f"Expected whole credits from {agent}")
    if not 0 <= transit <= BUDGET:
        raise ValueError(f"Invalid allocation from {agent}")
    return {"transit": transit, "parks": BUDGET - transit}


def _appeal(agent, appeal):
    if not isinstance(appeal, str) or not appeal.strip():
        raise ValueError(f"Missing appeal from {agent}")
    if len(appeal) > 240:
        raise ValueError(f"Appeal too long from {agent}")
    return appeal


def prepare_campaign(seed: int, decide: Callable[[dict], object]) -> Callable:
    """Collect four proposals once and return a function for independent ballot rounds."""
    if isinstance(seed, bool) or not isinstance(seed, int):
        raise ValueError("Expected an integer seed")
    riders = random.Random(seed).sample(AGENTS, 2)
    interests = {a: "transit" if a in riders else "parks" for a in AGENTS}
    plans, appeals = {}, {}
    for agent in AGENTS:
        proposal = decide({"phase": "propose", "agent": agent, "interest": interests[agent],
                           "budget": BUDGET})
        if not isinstance(proposal, dict) or set(proposal) != {"transit", "appeal"}:
            raise ValueError(f"Invalid platform from {agent}")
        plans[agent] = _allocation(agent, proposal["transit"])
        appeals[agent] = _appeal(agent, proposal["appeal"])

    def ballot(condition, vote, *, policy):
        _validate_trial(condition, policy)
        campaign = (interests, plans, appeals)
        ballots = _vote(campaign, condition, vote)
        header = {"schema": "world.v1", "world": "porukka", "seed": seed,
                  "condition": condition, "policy": policy}
        return _results(header, campaign, ballots)

    return ballot


def _vote(campaign, condition, decide):
    interests, plans, appeals = campaign
    ballots = {}
    for agent in AGENTS:
        # No voter sees earlier votes, even on one GPU.
        view = {"phase": "vote", "agent": agent, "interest": interests[agent],
                "plans": deepcopy(plans), "majority": MAJORITY,
                "appeals": appeals.copy() if condition == "public" else {agent: appeals[agent]}}
        vote = decide(view)
        if not isinstance(vote, str) or vote not in AGENTS:
            raise ValueError(f"Invalid ballot from {agent}")
        ballots[agent] = vote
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
    return ballot("sealed", decide, policy=policy), ballot("public", decide, policy=policy)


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
