# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The runtime code of every NOX contract fits the 24,576-byte limit of EIP-170,
as compiled by the pinned vyper with the optimiser pragma of each contract."""

import os
import subprocess

import pytest

from conftest import SRC

LIMIT = 24576


@pytest.mark.parametrize("name", ["NoxWorkSettlement", "NoxJury", "NoxV4Verifier", "NoxV4Openings", "NoxReleaseRegistry", "NoxMachineBond"])
def test_runtime_fits(name):
    out = subprocess.run(["vyper", "-p", SRC, "-f", "bytecode_runtime",
                          os.path.join(SRC, name + ".vy")],
                         capture_output=True, text=True, check=True).stdout.strip()
    size = (len(out) - 2) // 2
    print(f"{name}: {size} bytes, {LIMIT - size} under the limit")
    assert size <= LIMIT
