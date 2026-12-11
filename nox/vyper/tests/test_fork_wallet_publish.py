# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The release publish of the wallet, byte for byte, on a fork of Ethereum
mainnet, run only when NOX_FORK_RPC names an RPC endpoint (read-only, as
test_fork_market.py). tests/fixtures/wallet_publish.json holds the calldata
capsule_wallet_nonos builds on the work market (intent/entry_publish.rs,
pinned by wallet_proofs publisher_tests/publish_golden.rs) for the machine
the fork kit registers first: its id is keccak256(MACHINE_TAG,
keccak256("fork-ek0")), as NoxMachineBond derives it, and its operator the
address of the key keccak256("fork-op0"). Sent from that operator to
NoxListingRegistry it lands, and releaseOf reads back the row bound to the
machine; sent from any other account it reverts "not operator"."""

import json
import os

import boa
import pytest

from fork import RPC, rpc_retry
from test_fork_market import deployed, deploy_plan

pytestmark = pytest.mark.skipif(not RPC, reason="NOX_FORK_RPC not set")
FIXTURE = os.path.join(os.path.dirname(__file__), "fixtures", "wallet_publish.json")


def word(hex_):
    return bytes.fromhex(hex_.removeprefix("0x"))


@rpc_retry
def test_the_wallets_publish_lands_from_the_machines_operator_only():
    with open(FIXTURE) as f:
        fx = json.load(f)
    _, _, _, k, at, mid = deployed(False)
    op = k.ops[0].public_key.to_checksum_address()
    assert mid == k.mid(0) == word(fx["machine_id"]), "the fixture names the machine of the kit"
    assert op.lower() == fx["from"], "the fixture sender is the operator of the machine"
    assert fx["to"] == "NoxListingRegistry"
    lr = at[fx["to"]]
    data = word(fx["calldata"])

    stranger = boa.env.generate_address("stranger")
    with pytest.raises(Exception) as refused:
        boa.env.raw_call(lr, sender=stranger, data=data)
    assert "not operator" in str(refused.value)

    boa.env.raw_call(lr, sender=op, data=data)
    r = deploy_plan._at("NoxListingRegistry", lr)
    lid, rid = word(fx["listing_id"]), word(fx["release_id"])
    assert r.listingIdOf(word(fx["publisher_key"]), word(fx["app_id_hash"])) == lid
    release_hash, bond_id, published_at, withdrawn = tuple(r.releaseOf(lid, rid))
    assert (release_hash, bond_id) == (word(fx["release_hash"]), mid)
    assert published_at != 0 and withdrawn is False
