# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every checker of the self-test, fed an empty, a failed and a dead run,
passes none of them.

A checker is a top-level function named verdict, judge, summary, control or
case in a package of the self-test (PACKAGES, checkers.py): found by that
rule, not by a list, so a new one is never missed. Each must be in CHECKERS
with its four runs: one that passes, which keeps the test from passing by a
checker that passes nothing, and an empty, a failed and a dead run, none of
which may pass. A checker with no entry, an entry for no checker, or an
entry short of a run fails the suite (test_bad_runs.py)."""
