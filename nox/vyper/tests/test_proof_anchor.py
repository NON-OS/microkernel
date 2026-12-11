# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxProofAnchor, call by call: anchor and anchoredAt, the first anchoring
of a triple kept, each revert, and the calls the wallet sends (kind 8, one
kind-1 anchor per proof_anchors word scoped to the listing id,
capsule_wallet_nonos intent/entry_release.rs) read back as its landed check
reads view 50 (one uint64, nonzero once landed)."""

import os

import boa
import pytest
from eth_utils import keccak

from conftest import SRC, nox_load

ANCHORED_TOPIC = keccak(b"Anchored(bytes32,uint8,bytes32,address)")
A, SCOPE = keccak(b"proof container root"), keccak(b"listing id")


@pytest.fixture
def p():
    return nox_load(os.path.join(SRC, "NoxProofAnchor.vy"))


def raw_logs(c):
    return [([t.to_bytes(32, "big") for t in topics], bytes(data))
            for _, topics, data in c._computation.get_log_entries()]


def test_kind_one_is_the_only_kind(p):
    assert p.RELEASE_PROOF() == 1
    for kind in (0, 2, 255):
        with boa.reverts("unknown kind"):
            p.anchor(A, kind, SCOPE)


def test_a_zero_anchor_is_refused(p):
    with boa.reverts("zero anchor"):
        p.anchor(b"\x00" * 32, 1, SCOPE)


def test_anchor_records_the_block_and_logs_the_sender(p):
    boa.env.time_travel(blocks=7)
    who = boa.env.generate_address("anyone")
    assert p.anchoredAt(A, 1, SCOPE) == 0
    with boa.env.prank(who):
        p.anchor(A, 1, SCOPE)
    [(topics, data)] = raw_logs(p)
    assert p.anchoredAt(A, 1, SCOPE) == boa.env.evm.patch.block_number
    assert topics == [ANCHORED_TOPIC, A, (1).to_bytes(32, "big"), SCOPE]
    assert data == bytes(12) + bytes.fromhex(str(who)[2:])


def test_the_first_anchoring_is_kept_and_a_later_one_changes_nothing(p):
    p.anchor(A, 1, SCOPE)
    first = p.anchoredAt(A, 1, SCOPE)
    boa.env.time_travel(blocks=10)
    with boa.env.prank(boa.env.generate_address("later")):
        p.anchor(A, 1, SCOPE)
    assert raw_logs(p) == []
    assert p.anchoredAt(A, 1, SCOPE) == first


def test_triples_are_independent(p):
    p.anchor(A, 1, SCOPE)
    other = keccak(b"other")
    assert p.anchoredAt(other, 1, SCOPE) == 0 and p.anchoredAt(A, 1, other) == 0
    assert p.anchoredAt(A, 2, SCOPE) == 0
    boa.env.time_travel(blocks=2)
    p.anchor(A, 1, other)
    assert p.anchoredAt(A, 1, other) == p.anchoredAt(A, 1, SCOPE) + 2


def test_the_wallets_anchor_calls_land(p):
    """The calldata of Kind 8 as capsule_wallet_nonos encodes it (selector
    0x5c4993f7, the anchor, the kind as a word, the listing id), each
    proof_anchors word once and a repeated word as well; view 50 answer
    is one nonzero uint64 word."""
    words = [b"\xa1" * 32, b"\xa2" * 32, b"\xa1" * 32]
    for w in words:
        boa.env.raw_call(p.address, data=bytes.fromhex("5c4993f7") + w
                         + (1).to_bytes(32, "big") + SCOPE)
    for w in words:
        out = boa.env.raw_call(p.address, data=bytes.fromhex("c4aea52d") + w
                               + (1).to_bytes(32, "big") + SCOPE).output
        assert len(out) == 32 and int.from_bytes(out, "big") != 0


def test_a_kind_wider_than_uint8_is_refused(p):
    with pytest.raises(Exception):
        boa.env.raw_call(p.address, data=bytes.fromhex("5c4993f7") + A
                         + (257).to_bytes(32, "big") + SCOPE)


def test_no_call_takes_value(p):
    who = boa.env.generate_address("payer")
    boa.env.set_balance(who, 10)
    with pytest.raises(Exception):
        boa.env.raw_call(p.address, sender=who, value=1, data=bytes.fromhex("5c4993f7") + A
                         + (1).to_bytes(32, "big") + SCOPE)
