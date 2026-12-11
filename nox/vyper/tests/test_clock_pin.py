# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The shared fixtures pin the test chain clock and keep no Hypothesis
example database, so a seed names one exact run."""

import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

PROBE = """
import sys
sys.path.insert(0, sys.argv[1])
import conftest, boa
from hypothesis import settings
print(boa.env.evm.patch.timestamp, conftest.CLOCK, settings().database)
"""


def probe():
    out = subprocess.run([sys.executable, "-I", "-c", PROBE, HERE],
                         capture_output=True, text=True, check=True)
    return out.stdout.split()


def test_a_session_starts_at_the_pinned_clock():
    stamp, clock, database = probe()
    assert stamp == clock == "1800000000"
    assert database == "None"


def test_two_sessions_start_at_the_same_clock():
    assert probe() == probe()
