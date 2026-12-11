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


def test_the_thirteen_transactions_in_nonce_order(both):
    _, _, d = both
    rows = d["transactions"]
    assert [r["nonce"] for r in rows] == list(range(13))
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
    assert waiting == {"NoxMachineBond", "NoxWorkSettlement", "NoxChunkEscrow", "NoxJury"}
    for r in rows.values():
        assert r["compiled_runtime_keccak"].startswith("0x") and len(r["initcode_keccak"]) == 66


EIP_170 = 24_576
OSAKA_TX_CAP = 2**24  # EIP-7825


def test_every_contract_fits_eip_170_and_every_creation_the_osaka_cap(both):
    """Each deployed code, immutables included, as the chain holds it after
    the deploy, at most 24,576 bytes (EIP-170), each creation under
    the Osaka per-transaction gas cap of 2^24 (EIP-7825); the margins
    print with -s."""
    rows, _, _ = both
    for name, r in rows.items():
        print(f"{name:20s} {r['bytes']:>6,} B, margin {EIP_170 - r['bytes']:>6,}; "
              f"creation {r['creation_gas']:>10,} gas, margin {OSAKA_TX_CAP - r['creation_gas']:>10,}")
        assert r["bytes"] <= EIP_170, name
        assert r["creation_gas"] < OSAKA_TX_CAP, name
