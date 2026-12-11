# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxMachineBond, path by path: registration with a TPM quote signed by an
enrolled P-256 attestation key and every reason it is refused; exit and
withdrawal; equivocation and contradiction proved by anyone; slashing and
locking by lockers only; forfeit by the jury only; the cap."""

import boa
import pytest
from eth_hash.auto import keccak

import p256
from bond_kit import ANCHOR, CAP_START, MIN_BOND, POSTURE, Kit, proof
from conftest import load, nox_load

DAY = 86400
EPOCH = 7200


@pytest.fixture
def k(token):
    return Kit(token)


def test_a_machine_registers_and_every_refusal_holds(k):
    op = k.ops[0].public_key.to_checksum_address()
    ref = boa.env.evm.patch.block_number - 1
    q, r, s = k.signed_quote(0, op, ref)
    reg = k.registration(0, op, op, ref)
    k.token.mint(op, 10 * MIN_BOND)
    with boa.env.prank(op):
        k.token.approve(k.b.address, 10 * MIN_BOND)
        with boa.reverts("not enrolled"):
            k.b.register(reg, POSTURE, q, r, s, proof(k.levels, 1), MIN_BOND)
        with boa.reverts("bond too small"):
            k.b.register(reg, POSTURE, q, r, s, proof(k.levels, 0), MIN_BOND - 1)
        with boa.reverts("quote signature"):
            k.b.register(reg, POSTURE, q, s, r, proof(k.levels, 0), MIN_BOND)
        other = k.ops[1].public_key.to_checksum_address()
        bad = reg[:3] + (other,) + reg[4:]
        # Sent by that other operator, so the quote, which binds the first,
        # is what refuses it.
        with boa.env.prank(other), boa.reverts("quote"):
            k.b.register(bad, POSTURE, q, r, s, proof(k.levels, 0), MIN_BOND)
        k.reg.set_live(ANCHOR, k.release, False)
        with boa.reverts("release not live"):
            k.b.register(reg, POSTURE, q, r, s, proof(k.levels, 0), MIN_BOND)
        k.reg.set_live(ANCHOR, k.release, True)
        mid = k.b.register(reg, POSTURE, q, r, s, proof(k.levels, 0), MIN_BOND)
        with boa.reverts("already registered"):
            k.b.register(reg, POSTURE, q, r, s, proof(k.levels, 0), MIN_BOND)
    assert mid == k.mid(0) and k.b.machineOf(mid)[3] == 1
    # A reference block that is the current one or older than 256 is
    # refused before the quote is read.
    for stale in (boa.env.evm.patch.block_number, boa.env.evm.patch.block_number - 257):
        with boa.env.prank(op), boa.reverts("stale ref block"):
            k.b.register(k.registration(1, op, op, stale), POSTURE, q, r, s, proof(k.levels, 1), MIN_BOND)


def test_exit_takes_21_days_and_nothing_locked(k):
    mid = k.register(0)
    owner = k.b.ownerOf(mid)
    with boa.reverts("not owner"):
        k.b.requestExit(mid)
    k.reg.lock(k.b.address, mid, MIN_BOND // 10)
    with boa.env.prank(owner):
        k.b.requestExit(mid)
        with boa.reverts("exit pending"):
            k.b.withdrawBond(mid)
    boa.env.time_travel(seconds=21 * DAY)
    with boa.env.prank(owner), boa.reverts("still locked"):
        k.b.withdrawBond(mid)
    k.reg.unlock(k.b.address, mid, MIN_BOND // 10)
    with boa.env.prank(owner):
        k.b.withdrawBond(mid)
        k.b.withdrawCredit(owner)
    assert k.token.balanceOf(owner) == MIN_BOND and k.b.totalBonded() == 0


def test_equivocation_and_contradiction_take_the_whole_bond(k):
    a, b, c = k.register(0, 4 * MIN_BOND), k.register(1, 4 * MIN_BOND), k.register(2, 2 * MIN_BOND)
    prover = boa.env.generate_address("prover")
    s1, g1 = k.statement(0, body=b"\x01" * 32)
    s2, g2 = k.statement(0, body=b"\x02" * 32)
    assert k.b.verifyStatement(s1, g1)
    with boa.reverts("not lying"):
        k.b.proveEquivocation(s1, g1, s1, g1)
    with boa.reverts("bad signature"):
        k.b.proveEquivocation(s1, g2, s2, g2)
    with boa.env.prank(prover):
        k.b.proveEquivocation(s1, g1, s2, g2)
    assert k.b.machineOf(a)[3] == 4 and k.b.credit(prover) == 2 * MIN_BOND
    st, sig = k.statement(1, attestation=0)
    with boa.reverts("not lying"):
        k.b.proveContradiction(st, sig)
    st, sig = k.statement(1, attestation=5)
    with boa.env.prank(prover):
        k.b.proveContradiction(st, sig)
    assert k.b.machineOf(b)[3] == 4
    owner = k.b.ownerOf(c)
    k.b.claimRewards(c)
    assert k.b.credit(owner) <= 2 * MIN_BOND + 2 * MIN_BOND


def test_only_lockers_lock_and_slash_and_only_the_jury_forfeits(k):
    mid = k.register(0, 2 * MIN_BOND)
    with boa.reverts("not locker"):
        k.b.lock(mid, 1)
    with boa.reverts("not slasher"):
        k.b.slashFor(mid, k.outside)
    with boa.reverts("not locker"):
        k.b.forfeit([mid], 1, [])
    k.reg.set_live(ANCHOR, k.release, False)
    with boa.reverts("not active"):
        k.reg.lock(k.b.address, mid, 1)
    k.reg.set_live(ANCHOR, k.release, True)
    # A forfeit takes a seat, so the jury seats the machine first, once an
    # epoch has begun since it registered (review J1).
    with boa.reverts("not jury"):
        k.b.seat(mid, MIN_BOND)
    with boa.env.prank(k.jury):
        with boa.reverts("not drawable"):
            k.b.seat(mid, MIN_BOND)
        boa.env.time_travel(blocks=EPOCH)
        k.b.seat(mid, MIN_BOND)
        assert k.b.forfeit([mid], MIN_BOND, [k.outside]) == MIN_BOND
    assert k.b.machineOf(mid)[9] == MIN_BOND
    k.reg.slash(k.b.address, mid, k.outside)
    k.reg.unlock(k.b.address, mid, 5)
    assert k.b.machineOf(mid)[9] == 0 and k.b.machineOf(mid)[3] == 4


def test_a_slash_with_no_other_active_bond_burns_the_pot(k):
    """Half a slashed bond goes to the prover; the other half is spread over
    the active bonds. With none left it is burned (review T1): the supply
    drops by it and no address is credited."""
    mid = k.register(0, 2 * MIN_BOND)
    supply, held = k.token.totalSupply(), k.token.balanceOf(k.b.address)
    k.reg.slash(k.b.address, mid, k.outside)
    assert k.b.totalActiveBond() == 0
    assert k.b.credit(k.outside) == MIN_BOND
    assert k.token.totalSupply() == supply - MIN_BOND
    assert k.token.balanceOf(k.b.address) == held - MIN_BOND
    assert k.b.totalCredit() == MIN_BOND and k.b.undistributed() == 0


def test_the_cap_holds(k):
    k.register(0, CAP_START)
    with boa.reverts("over cap"):
        k.register(1, MIN_BOND)


def test_the_quote_must_bind_the_posture_the_kernel_folds(k):
    """A quote whose qualifyingData binds another posture, or the bare
    challenge, is refused; re-attestation binds it the same way."""
    op = k.ops[0].public_key.to_checksum_address()
    ref = boa.env.evm.patch.block_number - 1
    q, r, s = k.signed_quote(0, op, ref)
    k.token.mint(op, MIN_BOND)
    other = (b"\xb1" * 32,) + POSTURE[1:]
    with boa.env.prank(op):
        k.token.approve(k.b.address, MIN_BOND)
        with boa.reverts("quote"):
            k.b.register(k.registration(0, op, op, ref), other, q, r, s, proof(k.levels, 0), MIN_BOND)
        mid = k.b.register(k.registration(0, op, op, ref), POSTURE, q, r, s, proof(k.levels, 0),
                           MIN_BOND)
        q2, r2, s2 = k.signed_quote(0, op, ref)
        k.b.reattest(mid, k.image, ANCHOR, ref, POSTURE, q2, r2, s2)
    assert k.b.machineOf(mid)[2] == 2


def test_genesis_releases_count_for_180_days_only(token):
    """With no admin to publish a release, the first machines bond on a
    release named at deployment: with no anchor, it counts for 180 days;
    after that a machine on it is no longer active and none registers on it."""
    k = Kit(token, genesis=True)
    zero = b"\x00" * 32
    k.reg.set_live(ANCHOR, k.release, False)
    mid = k.register(0, anchor=zero)
    assert k.b.isActive(mid)
    k.reg.lock(k.b.address, mid, 1)
    boa.env.time_travel(seconds=180 * DAY)
    assert not k.b.isActive(mid)
    with boa.reverts("not active"):
        k.reg.lock(k.b.address, mid, 1)
    with boa.reverts("release not live"):
        k.register(1, anchor=zero)


def test_a_release_outside_genesis_needs_the_registry(k):
    with boa.reverts("release not live"):
        k.register(0, anchor=b"\x00" * 32)


def test_a_posture_without_confined_dma_is_refused(k):
    """No IOMMU or an unknown one, one not enforcing, a grant left
    unconfined, or a device left in an identity domain: refused, whatever
    the quote."""
    op = k.ops[0].public_key.to_checksum_address()
    ref = boa.env.evm.patch.block_number - 1
    k.token.mint(op, MIN_BOND)
    p = POSTURE[:2]
    for bad in (p + (0, True, 0, 0), p + (5, True, 0, 0), p + (1, False, 0, 0),
                p + (1, True, 1, 0), p + (1, True, 0, 1)):
        q, r, s = k.signed_quote(0, op, ref, posture=bad)
        with boa.env.prank(op):
            k.token.approve(k.b.address, MIN_BOND)
            with boa.reverts("dma not confined"):
                k.b.register(k.registration(0, op, op, ref), bad, q, r, s, proof(k.levels, 0), MIN_BOND)


def test_a_balance_that_moves_without_a_transfer_stops_new_bonds(k):
    """NOX must be a plain fixed-supply ERC-20. If the balance of the bond ever
    falls below what it owes, it says so and takes no new bond."""
    mid = k.register(0, 2 * MIN_BOND)
    assert k.b.solvent()
    k.token.rebase_down(k.b.address, 1)
    assert not k.b.solvent()
    owner = k.b.ownerOf(mid)
    k.token.mint(owner, MIN_BOND)
    with boa.env.prank(owner):
        k.token.approve(k.b.address, MIN_BOND)
        with boa.reverts("insolvent"):
            k.b.topUpBond(mid, MIN_BOND)
    with boa.reverts("insolvent"):
        k.register(1)


def test_the_bond_takes_only_the_pinned_quote_check(token):
    """The pinned hash is NoxQuoteCheck as compiled here; a contract that
    answers True to every quote is refused at deployment."""
    import os
    import re
    import subprocess
    from conftest import SRC
    from eth_hash.auto import keccak
    out = subprocess.run(["vyper", "-p", SRC, "-f", "bytecode_runtime",
                          os.path.join(SRC, "NoxQuoteCheck.vy")],
                         capture_output=True, text=True, check=True).stdout.strip()
    with open(os.path.join(SRC, "bond_state.vy")) as f:
        pinned = re.search(r"QUOTE_CHECK_CODEHASH: constant\(bytes32\) = 0x([0-9a-f]{64})", f.read())
    assert keccak(bytes.fromhex(out[2:])).hex() == pinned.group(1)
    yes = boa.loads("@external\n@view\ndef check(a: bytes32) -> bool:\n    return True\n")
    with boa.reverts("quote check"):
        nox_load(os.path.join(SRC, "NoxMachineBond.vy"), token.address, k_addr(), k_addr(),
                 k_addr(), yes.address, [], [b"\x01" * 32], [], 10**18, 10**22, 10**24, k_addr())


def k_addr():
    return boa.env.generate_address("any")


def test_a_quote_binding_another_capsule_set_is_refused(k):
    """The release a machine proves is its image with the capsule set its
    quote binds. A capsule missing, extra or changed names a release the
    registry never accepted, and the bond refuses it."""
    from bond_kit import CAPSULES, release_set
    op = k.ops[0].public_key.to_checksum_address()
    ref = boa.env.evm.patch.block_number - 1
    k.token.mint(op, MIN_BOND)
    for capsules in (CAPSULES[:1], CAPSULES + [b"\x53" * 32], [b"\x59" * 32, CAPSULES[1]]):
        other = (POSTURE[0], release_set(capsules)) + POSTURE[2:]
        q, r, s = k.signed_quote(0, op, ref, posture=other)
        with boa.env.prank(op):
            k.token.approve(k.b.address, MIN_BOND)
            with boa.reverts("release not live"):
                k.b.register(k.registration(0, op, op, ref), other, q, r, s, proof(k.levels, 0), MIN_BOND)
    mid = k.register(0)
    assert k.b.attestedRelease(mid, 0) == k.release
