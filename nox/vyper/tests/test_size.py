# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployed code of every NOX contract fits the 24,576-byte limit of EIP-170,
as compiled by the pinned vyper with the optimiser pragma of each contract.
Deployed code is the runtime code and, after it, the immutable data the
constructor writes, which the limit counts too."""

import json
import os
import subprocess

import pytest

from conftest import SRC

LIMIT = 24576
CONTRACTS = ["NoxWorkSettlement", "NoxJury", "NoxV4Verifier", "NoxV4Openings",
             "NoxReleaseRegistry", "NoxMachineBond", "NoxQuoteCheck", "NoxShieldPool",
             "NoxChunkEscrow", "NoxDepositForwarder", "NoxProofBounty",
             "NoxListingRegistry", "NoxProofAnchor"]


def vyper(fmt, name):
    return subprocess.run(["vyper", "-p", SRC, "-f", fmt, os.path.join(SRC, name + ".vy")],
                          capture_output=True, text=True, check=True).stdout.strip()


def immutable_bytes(layout):
    if isinstance(layout, dict) and "length" in layout:
        return layout["length"]
    if isinstance(layout, dict):
        return sum(immutable_bytes(v) for v in layout.values())
    return 0


def deployed_size(name):
    runtime = (len(vyper("bytecode_runtime", name)) - 2) // 2
    return runtime, immutable_bytes(json.loads(vyper("layout", name)).get("code_layout", {}))


@pytest.mark.parametrize("name", CONTRACTS)
def test_deployed_code_fits(name):
    runtime, data = deployed_size(name)
    size = runtime + data
    print(f"{name}: {runtime} + {data} immutable = {size} bytes, {LIMIT - size} under the limit")
    assert size <= LIMIT
