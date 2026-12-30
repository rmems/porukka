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


def _validate_trial(seed, condition, policy):
    # Exact integer checks exclude booleans, which isinstance(..., int) accepts.
    if type(seed) is not int or condition not in CONDITIONS:
        raise ValueError("Expected an integer seed and a known condition")
    if not isinstance(policy, str) or not policy.strip():
        raise ValueError("Name the policy used to generate decisions")


def _platform(agent, proposal):
    if type(proposal) is not dict or set(proposal) != {"transit", "appeal"}:
        raise ValueError(f"Invalid platform from {agent}")
    transit = proposal["transit"]
    if type(transit) is not int or not 0 <= transit <= BUDGET:
        raise ValueError(f"Invalid allocation from {agent}")
    appeal = proposal["appeal"]
    if type(appeal) is not str or not appeal.strip():
        raise ValueError(f"Missing appeal from {agent}")
    if len(appeal) > 240:
        raise ValueError(f"Appeal too long from {agent}")
    return {"transit": transit, "parks": BUDGET - transit}, appeal


def _campaign(seed, decide):
    riders = random.Random(seed).sample(AGENTS, 2)
    interests = {a: "transit" if a in riders else "parks" for a in AGENTS}
    plans, appeals = {}, {}
    for agent in AGENTS:
        proposal = decide({"phase": "propose", "agent": agent, "interest": interests[agent],
                           "budget": BUDGET})
        plans[agent], appeals[agent] = _platform(agent, proposal)
    return interests, plans, appeals


def _vote(campaign, condition, decide):
    interests, plans, appeals = campaign
    ballots = {}
    for agent in AGENTS:
        # No voter sees earlier votes, even on one GPU.
        view = {"phase": "vote", "agent": agent, "interest": interests[agent],
                "plans": deepcopy(plans), "majority": MAJORITY,
                "appeals": appeals.copy() if condition == "public" else {agent: appeals[agent]}}
        vote = decide(view)
        if type(vote) is not str or vote not in AGENTS:
            raise ValueError(f"Invalid ballot from {agent}")
        ballots[agent] = vote
    return ballots


def _election(seed, condition, decide, policy, campaign):
    interests, plans, appeals = deepcopy(campaign)
    ballots = _vote(campaign, condition, decide)
    counts = Counter(ballots.values())
    winner = next((a for a in AGENTS if counts[a] >= MAJORITY), None)

    def event(name, **data):
        return {"schema": "world.v1", "world": "porukka", "seed": seed,
                "condition": condition, "policy": policy, "event": name, "data": data}

    return [
        event("start", interests=interests, budget=BUDGET, majority=MAJORITY),
        event("actions", plans=plans, appeals=appeals, ballots=ballots),
        event("outcome", votes={a: counts[a] for a in AGENTS}, winner=winner,
              allocation=plans[winner].copy() if winner else None),
    ]


def play(seed: int, condition: str, decide: Callable[[dict], object], *, policy: str) -> list[dict]:
    """Collect private platforms, reveal the permitted information, then vote."""
    _validate_trial(seed, condition, policy)
    return _election(seed, condition, decide, policy, _campaign(seed, decide))


def play_pair(seed: int, decide: Callable[[dict], object], *, policy: str) -> tuple[list, list]:
    """Generate each platform once and reuse it for both sets of ballots."""
    _validate_trial(seed, "sealed", policy)
    campaign = _campaign(seed, decide)
    return (_election(seed, "sealed", decide, policy, campaign),
            _election(seed, "public", decide, policy, campaign))


def fixture(view):
    """Check the plumbing with fixed proposals and votes, without using a model."""
    if view["phase"] == "propose":
        return {"transit": 7 if view["interest"] == "transit" else 3,
                "appeal": f"Invest in {view['interest']}."}
    return view["agent"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--condition", choices=CONDITIONS, required=True)
    args = parser.parse_args()
    for row in play(args.seed, args.condition, fixture, policy="fixture"):
        print(json.dumps(row, sort_keys=True))
