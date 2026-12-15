# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxProofBounty at the bound its jury names: a verdict carries at most
five winners, one per seat of the panel, and a sixth is refused at the
ABI before any credit moves."""

import boa
import pytest
from eth.exceptions import Revert
from eth_abi import encode
from eth_utils import keccak

import bounty_kit as bk
from test_bounty import to_judging

SIG = "onVerdict(bytes32,uint256,bool,address[])"


@pytest.fixture
def w(token):
    return bk.deploy(token)


def test_a_verdict_of_five_winners_is_taken_and_of_six_refused(w):
    bid, _, _, jid = to_judging(w)
    winners = [boa.env.generate_address(f"winner{i}") for i in range(6)]
    sel = keccak(SIG.encode())[:4]

    def call(n):
        data = sel + encode(["bytes32", "uint256", "bool", "address[]"],
                            [jid, 0b11, False, winners[:n]])
        return boa.env.raw_call(w.b.address, sender=w.jury.address, data=data)

    with pytest.raises(Revert):
        call(6)
    assert w.b.bountyOfJury(jid) == bid
    call(5)
    assert w.b.bountyOfJury(jid) == b"\x00" * 32
    assert w.b.totalCredit() + w.b.held() == w.token.balanceOf(w.b.address)
