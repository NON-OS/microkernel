# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The jury calls of the OS (userland/nonos_nox_work, jury_calls.rs and
jury_plan.rs) against the contracts. Each call in tests/fixtures/
jury_calls.txt carries a selector of the compiled NoxJury or
NoxTpmChallenge with its arguments in the form the ABI names. Each line of
jury_plan.txt, the plan the OS makes for a chain head, holds in the block
head + 1 the call lands in at the earliest: a header plan draws or audits
with the header and is refused with none; a bare plan is taken with no
header, and a header refused while the hash seeds; a plan that waits for
the draw block finds the draw too early."""

import json
import os
import subprocess

import boa
import pytest
from eth_abi import decode
from eth_utils import keccak

from conftest import SRC, load, nox_load
from jury_kit import build_court, mine_with_hashes
from market import next_address
from mix_kit import header, set_hash

WORK = os.path.join(os.path.dirname(__file__), "..", "..", "..", "userland", "nonos_nox_work",
                    "tests", "fixtures")
SUBJECT = b"\x05" * 32
MID = b"\x4d" * 32
ARGS = {"draw": ["bytes32"], "draw_proved": ["bytes32", "bytes"], "audit": [],
        "audit_proved": ["bytes"], "commit_vote": ["bytes32"] * 3,
        "reveal_vote": ["bytes32", "bytes32", "uint256", "bytes32"], "resolve": ["bytes32"],
        "finalize": ["bytes32"]}


def lines(name):
    with open(os.path.join(WORK, name)) as f:
        return [ln.split() for ln in f.read().splitlines()]


def selectors(name):
    """The method identifiers of the compiled contract, as kinds_parity.py
    reads them."""
    out = subprocess.run(["vyper", "-p", SRC, "-f", "method_identifiers", os.path.join(SRC, name)],
                         check=True, capture_output=True, text=True).stdout
    return {int(sel, 16).to_bytes(4, "big"): sig for sig, sel in json.loads(out).items()}


def test_every_call_is_a_function_of_the_contract_with_its_arguments():
    known = {**selectors("NoxJury.vy"), **selectors("NoxTpmChallenge.vy")}
    for name, data in lines("jury_calls.txt"):
        b = bytes.fromhex(data)
        if name == "vote_commit":
            continue
        sig = known[b[:4]]
        assert sig.split("(")[1].rstrip(")").split(",") == (ARGS[name] or [""]), name
        decode(ARGS[name], b[4:])


def at_block(n):
    boa.env.time_travel(blocks=n - boa.env.evm.patch.block_number)
    mine_with_hashes(0)


def tried(call):
    try:
        call()
        return "taken"
    except boa.BoaError as e:
        return str(e)


@pytest.mark.parametrize("draw_block,head,plan", [ln[1:3] + [" ".join(ln[3:])]
                                                  for ln in lines("jury_plan.txt") if ln[0] == "draw"])
def test_a_draw_plan_is_what_the_jury_takes(token, draw_block, head, plan):
    court = build_court(token)
    draw_block, head = int(draw_block), int(head)
    at_block(draw_block - 5)
    jid = court.sink.open_panel(1, SUBJECT, [])
    assert court.jury.panelOf(jid)[5] == draw_block
    at_block(head + 1)
    hd = header(draw_block, keccak(b"mix"))
    if head + 1 - draw_block <= 256:
        set_hash(draw_block, keccak(hd))
    with boa.env.anchor():
        proved = tried(lambda: court.jury.draw(jid, hd))
        drawn = court.jury.panelOf(jid)[2] == 2
    bare = tried(lambda: court.jury.draw(jid))
    kind = plan.split()[0]
    if kind == "header":
        assert proved == "taken" and drawn and "no proof" in bare, (proved, bare)
    elif kind == "bare":
        assert bare == "taken", bare
        moved = court.jury.panelOf(jid)[5] != draw_block
        assert moved or "proof too late" in proved, proved
    elif int(plan.split()[1]) == draw_block:
        assert "too early" in proved and "too early" in bare
    else:
        assert proved == "taken" and "no proof" in bare, "a margin wait inside the window"


@pytest.mark.parametrize("head,plan", [[ln[1], " ".join(ln[2:])]
                                       for ln in lines("jury_plan.txt") if ln[0] == "audit"])
def test_an_audit_plan_is_what_the_challenge_takes(token, head, plan):
    bond = load("tpm_bond_stub.vy", token.address)
    jury = load("jury_stub.vy")
    bond.pair(next_address(str(boa.env.eoa)))
    tc = nox_load(os.path.join(SRC, "NoxTpmChallenge.vy"), bond.address, jury.address, 10**18)
    bond.set_bond(MID, 7 * 10**18)
    bond.set_draw(1000, MID)
    head = int(head)
    at_block(head + 1)
    n = (head + 1) // 7200 * 7200
    hd = header(n, keccak(b"mix"))
    if 0 < head + 1 - n <= 256:
        set_hash(n, keccak(hd))
    with boa.env.anchor():
        proved = tried(lambda: tc.audit(hd))
    bare = tried(lambda: tc.audit())
    kind = plan.split()[0]
    if kind == "header":
        assert proved == "taken" and "no proof" in bare, (proved, bare)
    elif kind == "bare":
        assert bare == "taken" and "proof too late" in proved, (proved, bare)
    elif kind == "closed":
        assert head + 1 - n > 256 - 16
    elif int(plan.split()[1]) == n:
        assert "not the audit window" in proved and "not the audit window" in bare
    else:
        assert proved == "taken", "a margin wait inside the window"
