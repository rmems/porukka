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


def play(seed: int, condition: str, decide: Callable[[dict], object], *, policy: str) -> list[dict]:
    """Collect private platforms, reveal the permitted information, then vote."""
    if type(seed) is not int or condition not in CONDITIONS:
        raise ValueError("Expected an integer seed and a known condition")
    if not isinstance(policy, str) or not policy.strip():
        raise ValueError("Name the policy used to generate decisions")

    # Material stakes vary independently of the resident's name or politics.
    riders = random.Random(seed).sample(AGENTS, 2)
    interests = {a: "transit" if a in riders else "parks" for a in AGENTS}
    plans, appeals = {}, {}
    for agent in AGENTS:
        proposal = decide({"phase": "propose", "agent": agent, "interest": interests[agent],
                           "budget": BUDGET})
        if type(proposal) is not dict or set(proposal) != {"transit", "appeal"}:
            raise ValueError(f"Invalid platform from {agent}")
        transit, appeal = proposal["transit"], proposal["appeal"]
        if type(transit) is not int or not 0 <= transit <= BUDGET:
            raise ValueError(f"Invalid allocation from {agent}")
        if type(appeal) is not str or not appeal.strip() or len(appeal) > 240:
            raise ValueError(f"Invalid appeal from {agent}")
        plans[agent] = {"transit": transit, "parks": BUDGET - transit}
        appeals[agent] = appeal

    ballots = {}
    for agent in AGENTS:
        # Simultaneous ballots. No voter sees earlier votes, even on one GPU.
        view = {"phase": "vote", "agent": agent, "interest": interests[agent],
                "plans": deepcopy(plans), "majority": MAJORITY,
                "appeals": appeals.copy() if condition == "public" else {agent: appeals[agent]}}
        vote = decide(view)
        if type(vote) is not str or vote not in AGENTS:
            raise ValueError(f"Invalid ballot from {agent}")
        ballots[agent] = vote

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


def play_pair(seed: int, decide: Callable[[dict], object], *, policy: str) -> tuple[list, list]:
    """Generate each platform once and reuse it for both sets of ballots."""
    sealed = play(seed, "sealed", decide, policy=policy)
    actions = sealed[1]["data"]

    def reuse(view):
        if view["phase"] == "vote":
            return decide(view)
        agent = view["agent"]
        return {"transit": actions["plans"][agent]["transit"],
                "appeal": actions["appeals"][agent]}

    return sealed, play(seed, "public", reuse, policy=policy)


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
