# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxProofBounty call by call, on the test bond and the test jury: every
external function, its effect and each of its reverts, and every branch of
a verdict (Bounty.lean `payout`)."""

import json
import os
import re
import subprocess

import boa
import pytest
from eth_utils import keccak

import bounty_kit as bk
from conftest import SRC, load, nox_load

REWARD = 10**20 + 11
DAY = bk.DAY


@pytest.fixture
def other():
    """An address outside the bounty, its bond and its jury."""
    return boa.env.generate_address("other")


@pytest.fixture
def w(token):
    return bk.deploy(token)


def post(w, sealed=False, reward=REWARD, poster=None, commit_in=DAY, reveal_for=2 * DAY):
    poster = poster or boa.env.generate_address("poster")
    w.token.mint(poster, reward + bk.JURY_FEE)
    t = bk.now()
    with boa.env.prank(poster):
        w.token.approve(w.b.address, reward + bk.JURY_FEE)
        fn = w.b.postSealed if sealed else w.b.post
        bid = fn(keccak(b"statement"), reward, t + commit_in, t + commit_in + reveal_for)
    return bid, poster


def claim(w, bid, seed, proof=b"proof"):
    mid, op = w.enrol(seed)
    ph, salt = keccak(proof + seed.encode()), keccak(b"salt" + seed.encode())
    with boa.env.prank(op):
        w.b.commit(bid, mid, bk.proof_commit(bid, mid, ph, salt))
    return mid, op, ph, salt


def reveal(w, bid, c):
    mid, op, ph, salt = c
    with boa.env.prank(op):
        w.b.reveal(bid, mid, ph, salt)


def to_judging(w, sealed=False, n=2, reveals=None):
    bid, poster = post(w, sealed)
    cs = [claim(w, bid, f"m{i}") for i in range(n)]
    boa.env.time_travel(seconds=DAY)
    for i in (range(n) if reveals is None else reveals):
        reveal(w, bid, cs[i])
    boa.env.time_travel(seconds=2 * DAY)
    jid = w.b.judge(bid)
    return bid, poster, cs, jid


def owner(w, c):
    return w.bond.ownerOf(c[0])


def sheet(w):
    return w.token.balanceOf(w.b.address) == w.b.totalCredit() + w.b.held()


JURORS = [keccak(b"juror%d" % i) for i in range(5)]


def drawn(w, jid):
    w.jury.draw_panel(jid, JURORS, bk.now() + DAY)


# Construction --------------------------------------------------------------

def test_construction_pairs_with_the_bond_and_the_jury(token, other):
    bond, jury, _ = bk._parts(token, bk.SEAT)
    path = os.path.join(SRC, "NoxProofBounty.vy")

    def attempt(client=True, bond_jury=True, named=True):
        at = bk.next_address(str(boa.env.eoa), 0)
        bond.set_client(at, client)
        bond.pair_jury(jury.address if bond_jury else other, token.address)
        jury.name_clients([other, at] if named else [other])
        return at, lambda: nox_load(path, bond.address, jury.address, 1)

    for kw, why in ((dict(client=False), "not paired"),
                    (dict(bond_jury=False), "not paired"), (dict(named=False), "not paired")):
        _, go = attempt(**kw)
        with boa.reverts(why):
            go()
    at, go = attempt()
    assert go().address == at


def test_constants_and_parameters(w):
    b = w.b
    assert (b.SUBJECT_PROOF(), b.MAX_CLAIMS(), b.MIN_REVEAL(), b.SEAL_FAILED_BIT(), b.WRAP_LEN()) \
        == (5, 8, 86400, 7, 80)
    assert (b.juryFee(), b.bond(), b.jury(), b.nox()) == \
        (bk.JURY_FEE, w.bond.address, w.jury.address, w.token.address)


def test_the_abi_has_no_setter_owner_pause_or_fee_setter():
    abi = json.loads(subprocess.run(["vyper", "-p", SRC, "-f", "abi",
                                     os.path.join(SRC, "NoxProofBounty.vy")],
                                    capture_output=True, text=True, check=True).stdout)
    changing = {f.get("name", f["type"]) for f in abi if f["type"] in ("function", "fallback")
                and f.get("stateMutability") == "nonpayable"}
    assert changing == {"post", "postSealed", "commit", "reveal", "judge", "onVerdict",
                        "setSealKey", "seal", "withdrawCredit", "fallback"}
    names = {f.get("name", "") for f in abi}
    assert not {n for n in names if re.search(r"(?i)owner|admin|pause|guardian|timelock|"
                                              r"upgrade|setJuryFee", n)}


# post ----------------------------------------------------------------------

def test_post_holds_reward_and_fee(w):
    bid, poster = post(w)
    assert bid == bk.bounty_id(w.b.address, poster, 0) and w.b.postNonce(poster) == 1
    r = w.b.bountyOf(bid)
    assert (r[0], r[2], r[3], r[4], r[7], r[13]) == (poster, REWARD, bk.JURY_FEE, bk.SEAT, 1, False)
    assert w.b.held() == REWARD + bk.JURY_FEE and sheet(w)
    sealed, _ = post(w, sealed=True, poster=poster)
    assert sealed == bk.bounty_id(w.b.address, poster, 1) and w.b.bountyOf(sealed)[13] is True


def test_post_refusals(w):
    p = boa.env.generate_address("p")
    w.token.mint(p, 10**22)
    t = bk.now()
    with boa.env.prank(p):
        w.token.approve(w.b.address, 10**22)
        with boa.reverts("bad windows"):
            w.b.post(b"\x00" * 32, 1, t, t + 2 * DAY)
        with boa.reverts("bad windows"):
            w.b.post(b"\x00" * 32, 1, t + DAY, t + 2 * DAY - 1)
        with boa.reverts("zero reward"):
            w.b.postSealed(b"\x00" * 32, 0, t + DAY, t + 2 * DAY)
        w.token.approve(w.b.address, 0)
        with boa.reverts():
            w.b.post(b"\x00" * 32, 1, t + DAY, t + 2 * DAY)


def test_post_refuses_a_payment_that_arrives_short():
    taxed = load("token.vy", 100)
    w = bk.deploy(taxed)
    with boa.reverts("fee charged"):
        post(w)


# commit and reveal -----------------------------------------------------------

def test_commit_locks_one_claim_lock(w):
    bid, _ = post(w)
    c = claim(w, bid, "a")
    r = w.b.bountyOf(bid)
    assert r[8] == 1 and r[10][0] == c[0] and w.bond.machineOf(c[0])[10] == bk.SEAT


def test_commit_refusals(w):
    bid, _ = post(w)
    mid, op = w.enrol("a")
    with boa.env.prank(op), boa.reverts("wrong state"):
        w.b.commit(b"\x01" * 32, mid, b"\x00" * 32)
    with boa.reverts("not operator"):
        w.b.commit(bid, mid, b"\x00" * 32)
    with boa.env.prank(op):
        w.b.commit(bid, mid, b"\x00" * 32)
        with boa.reverts("already claimed"):
            w.b.commit(bid, mid, b"\x00" * 32)
    poor, pop = w.enrol("poor", bond=bk.SEAT - 1)
    with boa.env.prank(pop), boa.reverts("bond too small"):
        w.b.commit(bid, poor, b"\x00" * 32)
    boa.env.time_travel(seconds=DAY)
    late, lop = w.enrol("late")
    with boa.env.prank(lop), boa.reverts("too late"):
        w.b.commit(bid, late, b"\x00" * 32)


@pytest.mark.parametrize("sealed, limit", [(False, 8), (True, 7)])
def test_a_bounty_takes_eight_claims_or_seven_sealed(w, sealed, limit):
    bid, _ = post(w, sealed)
    for i in range(limit):
        claim(w, bid, f"c{i}")
    mid, op = w.enrol("one-more")
    with boa.env.prank(op), boa.reverts("too many claims"):
        w.b.commit(bid, mid, b"\x00" * 32)


def test_reveal_opens_a_commitment_once(w):
    bid, _ = post(w)
    c = claim(w, bid, "a")
    with boa.env.prank(c[1]), boa.reverts("too early"):
        w.b.reveal(bid, c[0], c[2], c[3])
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(c[1]):
        with boa.reverts("commit mismatch"):
            w.b.reveal(bid, c[0], keccak(b"other"), c[3])
        w.b.reveal(bid, c[0], c[2], c[3])
        with boa.reverts("already revealed"):
            w.b.reveal(bid, c[0], c[2], c[3])
    r = w.b.bountyOf(bid)
    assert r[9] == 1 and r[12][0] == c[2]


def test_reveal_refusals(w):
    bid, _ = post(w)
    c = claim(w, bid, "a")
    other, oop = w.enrol("other")
    boa.env.time_travel(seconds=DAY)
    with boa.reverts("not operator"):
        w.b.reveal(bid, c[0], c[2], c[3])
    with boa.env.prank(oop), boa.reverts("not claimant"):
        w.b.reveal(bid, other, c[2], c[3])
    with boa.env.prank(c[1]), boa.reverts("wrong state"):
        w.b.reveal(b"\x02" * 32, c[0], c[2], c[3])
    boa.env.time_travel(seconds=2 * DAY)
    with boa.env.prank(c[1]), boa.reverts("too late"):
        w.b.reveal(bid, c[0], c[2], c[3])


# judge -----------------------------------------------------------------------

def test_nothing_revealed_returns_reward_and_fee_to_the_poster(w):
    bid, poster = post(w)
    c = claim(w, bid, "a")
    with boa.reverts("too early"):
        w.b.judge(bid)
    boa.env.time_travel(seconds=3 * DAY)
    assert w.b.judge(bid) == b"\x00" * 32
    assert w.b.credit(poster) == REWARD + bk.JURY_FEE and w.b.held() == 0
    assert w.b.bountyOf(bid)[7] == 3 and w.bond.machineOf(c[0])[10] == 0
    with boa.reverts("wrong state"):
        w.b.judge(bid)


def test_judge_opens_a_jury_without_the_claimants(w):
    bid, _, cs, jid = to_judging(w, n=3, reveals=[1])
    assert w.b.bountyOf(bid)[7] == 2 and w.b.bountyOf(bid)[14] == jid
    assert w.b.bountyOfJury(jid) == bid
    assert [w.jury.excluded(jid, i) for i in range(3)] == [c[0] for c in cs]
    assert w.jury.clientOf(jid) == w.b.address


# onVerdict -------------------------------------------------------------------

def test_on_verdict_refusals(w):
    _, _, _, jid = to_judging(w)
    with boa.reverts("not jury"):
        w.b.onVerdict(jid, 1, False, [])
    with boa.env.prank(w.jury.address), boa.reverts("unknown jury"):
        w.b.onVerdict(b"\x03" * 32, 1, False, [])


def test_the_earliest_passing_revealed_claim_wins(w):
    bid, poster, cs, jid = to_judging(w, n=3, reveals=[1, 2])
    j = [boa.env.generate_address(f"j{i}") for i in range(3)]
    supply = w.token.totalSupply()
    w.jury.deliver(jid, 0b111, False, j)
    assert w.b.credit(owner(w, cs[1])) == REWARD and w.b.credit(owner(w, cs[0])) == 0
    share = bk.JURY_FEE // 3
    assert [w.b.credit(a) for a in j] == [share] * 3
    # The remainder of the fee is burned (review T1).
    assert w.token.totalSupply() == supply - (bk.JURY_FEE - 3 * share) and w.b.credit(poster) == 0
    assert w.b.held() == 0 and sheet(w) and w.b.bountyOf(bid)[7] == 3
    assert all(w.bond.machineOf(c[0])[10] == 0 for c in cs)
    with boa.reverts("unknown jury"):
        w.jury.deliver(jid, 0b111, False, j)


def test_no_passing_claim_returns_the_reward(w):
    bid, poster, cs, jid = to_judging(w, n=2, reveals=[0])
    supply = w.token.totalSupply()
    w.jury.deliver(jid, 0b10, False, [])          # only the bit of the unrevealed claim
    # With no juror to pay, the whole fee is burned (review T1).
    assert w.b.credit(poster) == REWARD and w.token.totalSupply() == supply - bk.JURY_FEE


def test_a_failed_jury_returns_reward_and_fee(w):
    bid, poster, cs, jid = to_judging(w)
    w.jury.deliver(jid, 0, True, [])
    assert w.b.credit(poster) == REWARD + bk.JURY_FEE and w.b.held() == 0


def test_an_unsealed_sealed_bounty_defaults_to_its_claimants(w):
    bid, poster, cs, jid = to_judging(w, sealed=True, n=3, reveals=[0, 2])
    supply = w.token.totalSupply()
    w.jury.deliver(jid, 0b1, False, [poster])
    each = REWARD // 2
    assert w.b.credit(owner(w, cs[0])) == each and w.b.credit(owner(w, cs[2])) == each
    assert w.b.credit(owner(w, cs[1])) == 0
    assert w.b.credit(poster) == bk.JURY_FEE
    assert w.token.totalSupply() == supply - (REWARD - 2 * each)
    assert w.b.held() == 0 and sheet(w)


def test_a_failed_jury_on_an_unsealed_bounty_defaults_and_burns_the_fee(w):
    bid, poster, cs, jid = to_judging(w, sealed=True, n=3)
    supply = w.token.totalSupply()
    w.jury.deliver(jid, 0, True, [])
    each = REWARD // 3
    assert [w.b.credit(owner(w, c)) for c in cs] == [each] * 3
    # The fee and the remainder of the reward are burned (review T1).
    assert w.token.totalSupply() == supply - (bk.JURY_FEE + REWARD - 3 * each)
    assert w.b.credit(poster) == 0 and w.b.held() == 0 and sheet(w)


def test_a_sealed_bounty_follows_the_seal_failed_bit(w):
    for bit, expect_default in ((1 << 7) | 1, True), (1, False):
        bid, poster, cs, jid = to_judging(w, sealed=True, n=2)
        drawn(w, jid)
        with boa.env.prank(poster):
            w.b.seal(bid, jid, (b"",) * 5)
        w.jury.deliver(jid, bit, False, [])
        if expect_default:
            assert w.b.credit(owner(w, cs[1])) == REWARD // 2
        else:
            assert w.b.credit(owner(w, cs[0])) == REWARD


def test_a_sealed_bounty_whose_jury_fails_returns_to_the_poster(w):
    bid, poster, cs, jid = to_judging(w, sealed=True)
    drawn(w, jid)
    with boa.env.prank(poster):
        w.b.seal(bid, jid, (b"",) * 5)
    w.jury.deliver(jid, 0, True, [])
    assert w.b.credit(poster) == REWARD + bk.JURY_FEE


# setSealKey and seal ---------------------------------------------------------

def test_set_seal_key(w):
    mid, op = w.enrol("k")
    with boa.reverts("not operator"):
        w.b.setSealKey(mid, b"\x01" * 32)
    with boa.env.prank(op):
        w.b.setSealKey(mid, b"\x01" * 32)
    assert w.b.sealKey(mid) == b"\x01" * 32


def test_seal_refusals(w):
    bid, poster, cs, jid = to_judging(w, sealed=True)
    plain, pposter, _, pjid = to_judging(w)
    none = (b"",) * 5
    with boa.env.prank(pposter), boa.reverts("not sealed tests"):
        w.b.seal(plain, pjid, none)
    with boa.reverts("not poster"):
        w.b.seal(bid, jid, none)
    with boa.env.prank(poster):
        with boa.reverts("not its panel"):
            w.b.seal(bid, pjid, none)
        with boa.reverts("not its panel"):          # opened, not drawn
            w.b.seal(bid, jid, none)
    drawn(w, jid)
    w.bond.enrol(JURORS[2], cs[0][1], bk.RELEASE, 1)
    with boa.env.prank(cs[0][1]):
        w.b.setSealKey(JURORS[2], keccak(b"x25519"))
    with boa.env.prank(poster):
        with boa.reverts("bad wrap"):
            w.b.seal(bid, jid, none)
        with boa.reverts("bad wrap"):
            w.b.seal(bid, jid, (b"", b"", b"\x01" * 79, b"", b""))
        with boa.reverts("bad wrap"):
            w.b.seal(bid, jid, (b"\x01" * 80, b"", b"\x01" * 80, b"", b""))
        w.b.seal(bid, jid, (b"", b"", b"\x01" * 80, b"", b""))
        with boa.reverts("already sealed"):
            w.b.seal(bid, jid, (b"", b"", b"\x01" * 80, b"", b""))
    w.jury.deliver(jid, 1, False, [])
    with boa.env.prank(poster), boa.reverts("wrong state"):
        w.b.seal(bid, jid, none)


def test_seal_too_late_and_an_appeal_panel(w):
    bid, poster, cs, jid = to_judging(w, sealed=True)
    drawn(w, jid)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(poster), boa.reverts("too late"):
        w.b.seal(bid, jid, (b"",) * 5)
    aid = keccak(b"appeal")
    w.jury.set_appeal(aid, jid)
    w.jury.draw_panel(aid, JURORS, bk.now() + DAY)
    with boa.env.prank(poster):
        w.b.seal(bid, aid, (b"",) * 5)
    assert w.b.sealOf(aid) != b"\x00" * 32 and w.b.sealOf(jid) == b"\x00" * 32
    w.jury.deliver(jid, 1, False, [])               # the first panel was never sealed
    assert w.b.credit(owner(w, cs[0])) == REWARD // 2


def test_the_os_seal_call_reaches_seal(w):
    """seal(bytes32,bytes32,bytes[5]) (0x58df6d38) is served by __default__
    and stores the same hash as the tuple form."""
    assert bk.SEAL_BYTES5.hex() == "58df6d38"
    bid, poster, cs, jid = to_judging(w, sealed=True)
    drawn(w, jid)
    w.bond.enrol(JURORS[4], cs[0][1], bk.RELEASE, 1)
    with boa.env.prank(cs[0][1]):
        w.b.setSealKey(JURORS[4], keccak(b"x25519"))
    wraps = [b"", b"", b"", b"", b"\x09" * 80]
    raw(w.b.address, bk.seal_calldata(bid, jid, wraps), "not poster")
    raw(w.b.address, bk.seal_calldata(bid, jid, wraps[:4] + [b"\x09" * 81]), "bad wrap", poster)
    raw(w.b.address, bk.seal_calldata(bid, jid, wraps), None, poster)
    from eth_abi import encode
    assert w.b.sealOf(jid) == keccak(encode(["bytes[5]"], [wraps]))
    raw(w.b.address, b"\x12\x34\x56\x78" + b"\x00" * 200, "no such function")
    raw(w.b.address, bk.SEAL_BYTES5, "no such function")


def raw(to, data, why, sender=None):
    """A raw call that succeeds (why None) or reverts with `why`."""
    sender = sender or boa.env.eoa
    try:
        boa.env.raw_call(to, sender=sender, data=data)
    except Exception as e:
        assert why is not None and why.encode() in bytes(getattr(e, "args", [b""])[0] or b""), e
        return
    assert why is None, f"expected {why}"


# withdrawCredit --------------------------------------------------------------

def test_withdraw_credit(w):
    bid, poster, cs, jid = to_judging(w)
    w.jury.deliver(jid, 0, True, [])
    dst = boa.env.generate_address("dst")
    with boa.env.prank(poster):
        with boa.reverts("zero address"):
            w.b.withdrawCredit("0x" + "00" * 20)
        w.b.withdrawCredit(dst)
        with boa.reverts("nothing to withdraw"):
            w.b.withdrawCredit(dst)
    assert w.token.balanceOf(dst) == REWARD + bk.JURY_FEE and w.b.totalCredit() == 0 and sheet(w)
