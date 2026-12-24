# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every checker of the self-test, fed an empty, a failed and a dead run,
passes none of them.

A checker is a top-level function named verdict, judge, summary, control or
case in a package of the self-test or a folder under it (PACKAGES, checkers.py): found by that
rule, not by a list, so a new one is never missed. Each must be in CHECKERS
with its four runs: one that passes, which keeps the test from passing by a
checker that passes nothing, and an empty, a failed and a dead run, none of
which may pass. A checker with no entry, an entry for no checker, or an
entry short of a run fails the suite (test_bad_runs.py).

A detector is a function named refusal, failed or fatal there, which says
why a run or a plan is refused, or None. Each is listed with a clean run it
must not refuse and runs carrying its line, every one of which it must
refuse. An empty or a dead run gives a detector nothing to refuse; the
checkers are what fail those. Both rules read every folder of a package."""
