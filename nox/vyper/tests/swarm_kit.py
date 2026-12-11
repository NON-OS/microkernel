# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Keeps one rule of a stateful machine on in every case.

Swarm testing in Hypothesis switches a random subset of rules off for each
case. keep_on replaces the machine slot that draws that subset with one whose
at_least_one_of names a single rule, which forces that rule on
(featureflags.py, the forced draw). The slot is internal to Hypothesis 6.170.29,
the version pinned in requirements.txt; test_swarm_kit fails if it moves."""

from hypothesis import strategies as st
from hypothesis.strategies._internal.featureflags import FeatureStrategy


def keep_on(machine, name, seen=None):
    """Forces rule name on in every case of machine. seen, when given, gets
    one entry per draw of the flags: whether name came out on."""
    flags = FeatureStrategy(at_least_one_of={name})
    if seen is not None:
        flags = flags.map(lambda f: (seen.append(f.is_enabled(name)), f)[1])
    machine._rules_strategy.enabled_rules_strategy = st.shared(
        flags, key=("enabled rules", machine))
