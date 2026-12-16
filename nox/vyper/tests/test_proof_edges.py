# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxProofBounty at its edges: a verdict of at most five winners, each
reason an unmet bounty logs, a credit of one wei, and a seal whose wraps
are checked and logged juror by juror. The OS form of the seal call
keeps each wrap in its own place, and refuses as unknown only calldata
shorter than its 100 byte head."""

import boa
import pytest
from eth.exceptions import Revert
from eth_abi import encode
from eth_utils import keccak

import bounty_kit as bk
from test_bounty import DAY, JURORS, drawn, post, to_judging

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


def _unmet(logs):
    return [x.reason for x in logs if type(x).__name__ == "Unmet"]


def test_each_unmet_reason_is_logged_by_its_value(w):
    bid, _ = post(w)
    boa.env.time_travel(seconds=3 * DAY)
    w.b.judge(bid)
    assert _unmet(w.b.get_logs()) == [1]
    _, _, _, jid = to_judging(w)
    w.jury.deliver(jid, 0, False, [])
    assert _unmet(w.jury.get_logs(include_child_logs=True)) == [2]
    _, _, _, jid = to_judging(w)
    w.jury.deliver(jid, 0, True, [])
    assert _unmet(w.jury.get_logs(include_child_logs=True)) == [3]


def test_a_credit_of_one_wei_is_paid(token):
    w = bk.deploy(token, fee=0)
    bid, poster = post(w, reward=1)
    boa.env.time_travel(seconds=3 * DAY)
    w.b.judge(bid)
    assert w.b.credit(poster) == 1 and w.b.totalCredit() == 1


def _keyed(w, jurors):
    for i in jurors:
        op = boa.env.generate_address(f"juror-op{i}")
        w.bond.enrol(JURORS[i], op, bk.RELEASE, 1)
        with boa.env.prank(op):
            w.b.setSealKey(JURORS[i], keccak(b"x25519-%d" % i))


def test_each_wrap_is_checked_against_the_key_of_its_own_juror(w):
    bid, poster, _, jid = to_judging(w, sealed=True)
    drawn(w, jid)
    _keyed(w, [0])
    with boa.env.prank(poster):
        w.b.seal(bid, jid, (b"\xa0" * 80, b"", b"", b"", b""))
    assert w.b.sealOf(jid) != b"\x00" * 32


def test_the_sealed_log_carries_each_wrap_in_its_own_field(w):
    bid, poster, _, jid = to_judging(w, sealed=True)
    drawn(w, jid)
    _keyed(w, range(5))
    wraps = tuple(bytes([0xa0 + i]) * 80 for i in range(5))
    with boa.env.prank(poster):
        w.b.seal(bid, jid, wraps)
    (log,) = [x for x in w.b.get_logs() if type(x).__name__ == "Sealed"]
    assert (log.wrap0, log.wrap1, log.wrap2, log.wrap3, log.wrap4) == wraps


def test_the_os_seal_call_keeps_each_wrap_in_its_own_place(w):
    bid, poster, _, jid = to_judging(w, sealed=True)
    drawn(w, jid)
    _keyed(w, range(5))
    wraps = [bytes([0xa0 + i]) * 80 for i in range(5)]
    boa.env.raw_call(w.b.address, sender=poster, data=bk.seal_calldata(bid, jid, wraps))
    assert w.b.sealOf(jid) == keccak(encode(["bytes[5]"], [wraps]))


def test_os_calldata_under_100_bytes_is_an_unknown_function(w):
    with pytest.raises(Revert) as short:
        boa.env.raw_call(w.b.address, data=bk.SEAL_BYTES5 + b"\x00" * 95)
    assert b"no such function" in bytes(short.value.args[0])
    with pytest.raises(Revert) as head:
        boa.env.raw_call(w.b.address, data=bk.SEAL_BYTES5 + b"\x00" * 96)
    assert b"no such function" not in bytes(head.value.args[0] or b"")
