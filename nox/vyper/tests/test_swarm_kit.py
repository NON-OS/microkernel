# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The guard of swarm_kit.keep_on: the installed Hypothesis is the pinned
one, and a machine draws its rule flags from the slot keep_on replaces."""

from pathlib import Path

import hypothesis
from hypothesis import settings
from hypothesis.stateful import RuleBasedStateMachine, rule

from swarm_kit import keep_on

SEEN = []


def test_hypothesis_is_the_pinned_version():
    pins = (Path(__file__).parent / "requirements.txt").read_text().split()
    assert f"hypothesis=={hypothesis.__version__}" in pins


class Kept(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        keep_on(self, "advance", SEEN)

    @rule()
    def advance(self):
        pass

    @rule()
    def other(self):
        pass

    @rule()
    def third(self):
        pass


def test_the_machine_draws_from_the_replaced_slot():
    SEEN.clear()
    run = Kept.TestCase
    run.settings = settings(max_examples=50, stateful_step_count=5, deadline=None,
                            database=None)
    run("runTest").runTest()
    assert SEEN, "the replaced slot was never drawn: keep_on no longer takes effect"
    assert all(SEEN), "advance came out off: at_least_one_of no longer forces it"
