# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/mainnet_dossier.py held to what the OS already pins: run on the
devnet inputs of tools/devnet.py as chain 31337, every address it predicts
is the one devnet.rs names, every pin it gives is the full runtime hash of
devnet_pins.rs, and the contracts it reports "after deploy" are exactly
the three whose runtime holds their deploy time. No transaction leaves the
test EVM."""

import os
import sys

import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import code_pins  # noqa: E402
import devnet  # noqa: E402
import mainnet_dossier  # noqa: E402


@pytest.fixture(scope="module")
def both():
    d = mainnet_dossier.dossier(devnet.config(), devnet.CHAIN)
    return {r["contract"]: r for r in d["transactions"]}, code_pins.devnet_code(), d


def test_the_twelve_transactions_in_nonce_order(both):
    _, _, d = both
    rows = d["transactions"]
    assert [r["nonce"] for r in rows] == list(range(12))
    assert [r["contract"] for r in rows] == mainnet_dossier.deploy_plan.ORDER
    assert d["deployer"].lower() == devnet.DEPLOYER.lower()


def test_addresses_and_pins_are_the_ones_the_os_carries(both):
    rows, pinned, _ = both
    for contract, _, addr, _, h in pinned:
        row = rows[contract]
        assert row["address"].lower() == addr
        if row["pin"] != "after deploy":
            assert row["pin"] == "0x" + h.hex(), contract


def test_only_the_deploy_time_contracts_wait_for_their_block(both):
    rows, _, _ = both
    waiting = {c for c, r in rows.items() if r["pin"] == "after deploy"}
    assert waiting == {"NoxMachineBond", "NoxWorkSettlement", "NoxChunkEscrow"}
    for r in rows.values():
        assert r["compiled_runtime_keccak"].startswith("0x") and len(r["initcode_keccak"]) == 66
