# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""An endorsement key hash proves nothing on chain, so a stranger can
register the key hash of a real TPM first with a software key (review
B10). A TPM jury then slashes the fake. Before this rule the id stayed
SLASHED and the real TPM could never join; now a not-genuine verdict moves
the key to a fresh id, and every other slash keeps the id closed."""

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from bond_kit import MIN_BOND, TAG, Kit

SLASHED = 4


@pytest.fixture
def tpm():
    return boa.env.generate_address("tpm-challenge")


@pytest.fixture
def k(token, tpm):
    return Kit(token, tpm_challenge=tpm)


def test_the_first_id_is_the_hash_of_the_key_hash_alone(k):
    assert k.b.machineIdOf(k.eks[0]) == keccak(encode(["bytes32", "bytes32"],
                                                      [TAG["machine"], k.eks[0]]))


def test_a_fake_found_not_genuine_frees_the_key_for_its_tpm(k, tpm):
    real = k.eks[0]
    k.eks[1] = real  # the fake: key hash of TPM 0, software key 1
    fake = k.register(1)
    assert fake == k.b.machineIdOf(real)
    with boa.reverts("already registered"):
        k.register(0)
    challenger = boa.env.generate_address("challenger")
    with boa.env.prank(tpm):
        assert k.b.slashFor(fake, challenger) == MIN_BOND
    assert k.b.machineOf(fake)[3] == SLASHED
    fresh = k.b.machineIdOf(real)
    assert fresh != fake and fresh == keccak(encode(["bytes32", "bytes32", "uint256"],
                                                    [TAG["machine"], real, 1]))
    assert k.register(0) == fresh and k.b.isActive(fresh)
    # The fake id stays closed, and a second fake takes nothing: the key
    # now sits under an active id.
    with boa.reverts("already registered"):
        k.register(1)
    assert k.b.machineOf(fake)[3] == SLASHED


def test_any_other_slash_keeps_the_id_closed(k):
    mid = k.register(0)
    with boa.env.prank(k.settlement):
        k.b.slashFor(mid, k.outside)
    assert k.b.machineIdOf(k.eks[0]) == mid
    with boa.reverts("already registered"):
        k.register(0)
