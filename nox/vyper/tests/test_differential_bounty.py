# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Differential fuzzing of the proof bounty: NoxProofBounty.vy against the
Solidity reference (nox/package/contracts/src/NoxProofBounty.sol), each on
its own test bond and test jury, on the same fuzzed bounties: sealed or
not, any set of claims and reveals (some with the wrong salt), seal keys and
seals, and every verdict the jury can deliver.

The timelock of the reference, guardian, pause and setJuryFee are not driven:
the Vyper port has none (formal/Formal/Nox/Bounty.lean), so the reference
runs with the jury fee of its constructor throughout, as the port is fixed to.
Bounty ids, commitments and jury ids bind the address of each contract and
differ, so they are not compared. Everything else is: whether each call is
accepted, the credit of every party, the total credit and held funds, the
record of each bounty, every claim lock in the bond, and the seal hash. What the
reference credits its treasury the Vyper bounty burns (review T1); the
two are compared as one figure, and the burned NOX is added back to the
Vyper total and balance."""

import boa
import pytest
from eth_utils import keccak
from hypothesis import HealthCheck, event, given, settings, strategies as st

import bounty_kit as bk
import reference
from conftest import load

pytestmark = reference.gate(bk.ARTIFACT)
DAY = bk.DAY
JURORS = [keccak(b"xjuror%d" % i) for i in range(5)]
OPS = [boa.env.generate_address(f"xop{i}") for i in range(6)]
MIDS = [keccak(b"xmachine%d" % i) for i in range(6)]
POSTER = boa.env.generate_address("xposter")
WINNERS = [boa.env.generate_address(f"xwin{i}") for i in range(3)]


def world(token, treasury, reference_):
    w = bk.deploy_reference(token, treasury) if reference_ else bk.deploy(token)
    for mid, op in zip(MIDS, OPS):
        w.bond.enrol(mid, op, bk.RELEASE, 100 * bk.SEAT)
    for i, j in enumerate(JURORS):
        w.bond.enrol(j, OPS[i], bk.RELEASE, 1)
    return w


def accepted(who, fn, *args):
    try:
        with boa.env.prank(who):
            fn(*args)
        return True
    except Exception:
        return False


def run(w, s):
    """One bounty through every step `s` chooses; what each step did."""
    seen = []
    reward = s["reward"]
    w.token.mint(POSTER, reward + bk.JURY_FEE)
    supply = w.token.totalSupply()
    with boa.env.prank(POSTER):
        w.token.approve(w.b.address, reward + bk.JURY_FEE)
    t = bk.now()
    fn = w.b.postSealed if s["sealed"] else w.b.post
    bid = bk.bounty_id(w.b.address, POSTER, 0)
    seen.append(accepted(POSTER, fn, keccak(b"statement"), reward, t + DAY, t + DAY + s["window"]))
    for k in s["keys"]:
        seen.append(accepted(OPS[k], w.b.setSealKey, JURORS[k], keccak(bytes([k]))))
    for m in range(6):
        if s["claims"] >> m & 1:
            c = bk.proof_commit(bid, MIDS[m], keccak(MIDS[m]), keccak(b"salt"))
            seen.append(accepted(OPS[m], w.b.commit, bid, MIDS[m], c))
    boa.env.time_travel(seconds=DAY)
    for m in range(6):
        if s["reveals"] >> m & 1:
            salt = keccak(b"wrong") if s["wrong"] >> m & 1 else keccak(b"salt")
            seen.append(accepted(OPS[m], w.b.reveal, bid, MIDS[m], keccak(MIDS[m]), salt))
    boa.env.time_travel(seconds=s["window"])
    jid = None
    try:
        jid = w.b.judge(bid)
        seen.append(True)
    except Exception:
        seen.append(False)
    sealed_with = None
    if jid and jid != b"\x00" * 32:
        w.jury.draw_panel(jid, JURORS, bk.now() + DAY)
        if s["seal"]:
            wraps = [b"\x07" * 80 if k in s["keys"] else b"" for k in range(5)]
            if s["bad_wrap"]:
                wraps[0] = b"\x07" * 79
            seen.append(accepted(POSTER, lambda: boa.env.raw_call(
                w.b.address, sender=POSTER, data=bk.seal_calldata(bid, jid, wraps))))
            sealed_with = w.b.sealOf(jid)
        seen.append(accepted(POSTER, w.jury.deliver, jid, s["bits"], s["failed"],
                             WINNERS[:s["winners"]]))
    r = tuple(w.b.bountyOf(bid))
    people = [POSTER] + WINNERS + OPS
    # The one deliberate difference (review T1): what the reference credits
    # its treasury, the Vyper bounty burns. "sink" is that amount on each
    # side, and the burned NOX is added back to the Vyper total and balance,
    # so every other figure is compared to the wei.
    burned = 0 if w.treasury else supply - w.token.totalSupply()
    return {
        "accepted": seen,
        "credits": [w.b.credit(a) for a in people],
        "sink": w.b.credit(w.treasury) if w.treasury else burned,
        "total": w.b.totalCredit() + burned, "held": w.b.held(),
        "balance": w.token.balanceOf(w.b.address) + burned,
        # poster, statement, reward, fee, claim lock, ends from the post,
        # state, claims, revealed, claimants, proofs, sealedTests (commits
        # and juryId bind the contract address).
        "record": r[:5] + (r[5] - t, r[6] - t) + r[7:11] + (r[12], r[13]),
        "locks": [w.bond.machineOf(m)[10] for m in MIDS],
        "seal": sealed_with,
    }


steps = st.fixed_dictionaries({
    "sealed": st.booleans(),
    "reward": st.integers(1, 10**21),
    "window": st.sampled_from([DAY, 2 * DAY]),
    "keys": st.sets(st.integers(0, 4), max_size=5).map(sorted),
    "claims": st.integers(0, 63),
    "reveals": st.integers(0, 63),
    "wrong": st.sampled_from([0, 0, 1, 4, 9, 36]),
    "seal": st.booleans(),
    "bad_wrap": st.booleans(),
    "bits": st.integers(0, 255),
    "failed": st.booleans(),
    "winners": st.integers(0, 3),
})


@settings(max_examples=80, deadline=None,
          suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(s=steps)
def test_same_outcome_for_every_party(s):
    token = load("token.vy", 0)
    treasury = boa.env.generate_address("xtreasury")
    got = run(world(token, treasury, False), s)
    want = run(world(token, treasury, True), s)
    assert got == want
    state = {1: "open", 2: "judging", 3: "closed"}.get(got["record"][7], "none")
    event(f"{'sealed' if s['sealed'] else 'plain'}, {state}")


def test_the_reference_artifact_is_the_bounty_the_lean_model_ports():
    """The governance of the reference is what the port removes: its ABI has the
    timelock setJuryFee and the pause of the guardian, the port has neither."""
    import json
    with open(bk.ARTIFACT) as f:
        names = {e.get("name") for e in json.load(f)["abi"]}
    assert {"setJuryFee", "pause", "unpause", "timelock", "guardian"} <= names
    w = world(load("token.vy", 0), boa.env.generate_address("t"), False)
    for n in ("setJuryFee", "pause", "unpause", "timelock", "guardian", "paused"):
        assert not hasattr(w.b, n)
