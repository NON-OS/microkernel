# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Provable lying and its price
the operator of @notice A machine signs statements under EIP-712 (domain "NONOS
        Bond", version "1"). Anyone holding two of its statements for one
        slot that say different things, or one naming an attestation the
        machine never made or a release it did not attest, takes the whole
        bond: half to the prover, half to every other active bond. The
        settlement or the registry slashes a machine a jury found against,
        on the verdict it received; the jury itself never slashes, and takes
        up to a fixed amount of the free bond of each loser. No slash follows from a
        The answer of STARK verifier.
"""

uses: (bond_state, bond_reward)
import bond_state
import bond_reward

TYPEHASH: constant(bytes32) = keccak256(
    "Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,bytes32 body,bytes32 release,uint32 attestation)"
)
DOMAIN_TYPEHASH: constant(bytes32) = keccak256(
    "EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"
)
NAME: constant(String[10]) = "NONOS Bond"
VERSION: constant(String[1]) = "1"
NAME_HASH: constant(bytes32) = keccak256(NAME)
VERSION_HASH: constant(bytes32) = keccak256(VERSION)
HALF_N: constant(uint256) = 57896044618658097711785492504343953926418782139537452191302581570759080747168

struct Statement:
    machineId: bytes32
    kind: uint8
    subject: bytes32
    seq: uint64
    body: bytes32
    release: bytes32
    attestation: uint32

# Emitted when a machine loses its whole bond. Reason 1 is equivocation, 2
# contradiction, 3 a slash by the settlement or a client.
event Slashed:
    machineId: indexed(bytes32)
    reason: uint8
    prover: indexed(address)
    amount: uint256

# Emitted when the jury takes part of the free bond of a losing machine.
event Forfeited:
    machineId: indexed(bytes32)
    amount: uint256


@internal
@view
def _signed(s: Statement, sig: Bytes[96]) -> bool:
    """The operator of the machine signed `s`; a high s or a v other than 27 or
    28 is refused, so no signature has a second valid form."""
    operator: address = bond_state.machines[s.machineId].operator
    if operator == empty(address) or len(sig) != 65:
        return False
    r: uint256 = extract32(sig, 0, output_type=uint256)
    t: uint256 = extract32(sig, 32, output_type=uint256)
    v: uint256 = convert(slice(sig, 64, 1), uint256)
    if t > HALF_N or (v != 27 and v != 28):
        return False
    domain: bytes32 = keccak256(abi_encode(DOMAIN_TYPEHASH, NAME_HASH, VERSION_HASH, chain.id, self))
    sh: bytes32 = keccak256(abi_encode(TYPEHASH, s.machineId, s.kind, s.subject, s.seq, s.body,
                                       s.release, s.attestation))
    return ecrecover(keccak256(concat(b"\x19\x01", domain, sh)), v, r, t) == operator


@internal
def _slash(mid: bytes32, reason: uint8, prover: address) -> uint256:
    m: bond_state.Machine = bond_state._machine(mid)
    assert m.status == bond_state.ACTIVE or m.status == bond_state.EXITING, "nothing to slash"
    assert prover != empty(address), "zero address"
    bond_state._touch(mid)
    bond_state._harvest(mid)
    if m.status == bond_state.ACTIVE:
        bond_state._weigh_out(mid)
    bond_state.machines[mid].bond = 0
    bond_state.machines[mid].locked = 0
    bond_state.machines[mid].status = bond_state.SLASHED
    bond_state.machines[mid].rewardDebt = 0
    bond_state._sync(mid)
    bond_state.totalBonded -= m.bond
    half: uint256 = m.bond // 2
    bond_reward._credit(prover, half)
    bond_reward._distribute(m.bond - half)
    log Slashed(machineId=mid, reason=reason, prover=prover, amount=m.bond)
    log bond_state.BondChanged(machineId=mid, bond=0, locked=0)
    return m.bond


@internal
def _cut(mid: bytes32, amount: uint256):
    """Take `amount` out of the bond of an active or exiting machine, with the
    draw, warming and reward accounting a smaller bond needs."""
    m: bond_state.Machine = bond_state.machines[mid]
    bond_state._harvest(mid)
    if m.status == bond_state.ACTIVE:
        w: uint256 = bond_state.warming[mid]
        cold: uint256 = min(amount, w)
        bond_state.warming[mid] = w - cold
        bond_reward.totalActiveBond -= amount
    bond_state.machines[mid].bond = m.bond - amount
    bond_state.totalBonded -= amount
    bond_state._rebase(mid)
    bond_state._sync(mid)
    log Forfeited(machineId=mid, amount=amount)
    log bond_state.BondChanged(machineId=mid, bond=m.bond - amount,
                               locked=bond_state.machines[mid].locked)


@internal
def _forfeit_seat(mid: bytes32, seat: uint256) -> uint256:
    """A lost seat: the part of it locked is taken now, the part still owed
    becomes debt, taken from whatever bond frees later (`_settle`)."""
    m: bond_state.Machine = bond_state.machines[mid]
    if m.status != bond_state.ACTIVE and m.status != bond_state.EXITING:
        return 0
    bond_state._touch(mid)
    owed: uint256 = bond_state._seat_owed(mid)
    from_owed: uint256 = min(owed, seat)
    held: uint256 = min(seat - from_owed, m.locked)
    bond_state._set_owing(mid, owed - from_owed, bond_state._seat_debt(mid) + from_owed)
    bond_state.machines[mid].locked = m.locked - held
    if held != 0:
        self._cut(mid, held)
    taken: uint256 = self._settle(mid)
    bond_state._sync(mid)
    return held + taken


@internal
def _settle(mid: bytes32) -> uint256:
    """Bond that is free pays first what the machine owes its seats, into
    the seat locks, then its debt from forfeited seats, which is taken and
    returned (review J1). Nothing for a slashed or closed machine."""
    m: bond_state.Machine = bond_state.machines[mid]
    if m.status != bond_state.ACTIVE and m.status != bond_state.EXITING:
        return 0
    owed: uint256 = bond_state._seat_owed(mid)
    debt: uint256 = bond_state._seat_debt(mid)
    if owed == 0 and debt == 0:
        return 0
    bond_state._touch(mid)
    raw: uint256 = 0
    if m.bond > m.locked:
        raw = m.bond - m.locked
    paid: uint256 = min(owed, raw)
    taken: uint256 = min(debt, raw - paid)
    bond_state._set_owing(mid, owed - paid, debt - taken)
    bond_state.machines[mid].locked = m.locked + paid
    if taken != 0:
        self._cut(mid, taken)
    bond_state._sync(mid)
    return taken


@external
@view
def verifyStatement(s: Statement, sig: Bytes[96]) -> bool:
    """
    @notice Reports whether the operator of the machine signed a statement under
            the EIP-712 domain of this contract. A high s, a v other than 27 or
            28, or a signature not 65 bytes long is refused.
    @param s The statement.
    @param sig The 65-byte signature r, s, v.
    @return True if the signature recovers to the operator of the machine.
    """
    return self._signed(s, sig)


@external
@nonreentrant
def proveEquivocation(a: Statement, sigA: Bytes[96], b: Statement, sigB: Bytes[96]):
    """
    @notice Slashes a machine whose operator signed two statements with the
            same machine, kind, subject and seq but different bodies. Half
            the bond is credited to the caller.
    @param a The first statement.
    @param sigA The signature over `a`.
    @param b The second statement.
    @param sigB The signature over `b`.
    @dev Reverts if either signature is invalid, if the statements do not
         conflict, if the machine is unknown, or if it is neither active nor
         exiting.
    """
    self._r_bad_signature(self._signed(a, sigA) and self._signed(b, sigB))
    assert (a.machineId == b.machineId and a.kind == b.kind and a.subject == b.subject
            and a.seq == b.seq and a.body != b.body), "not lying"
    self._slash(a.machineId, 1, msg.sender)


@external
@nonreentrant
def proveContradiction(s: Statement, sig: Bytes[96]):
    """
    @notice Slashes a machine whose operator signed a statement naming an
            attestation the machine never made, or a release other than the
            one that attestation recorded. Half the bond is credited to the
            caller.
    @param s The statement.
    @param sig The signature over `s`.
    @dev Reverts if the signature is invalid, if the statement matches the
         machine attestation record, if the machine is unknown, or if it
         is neither active nor exiting.
    """
    self._r_bad_signature(self._signed(s, sig))
    m: bond_state.Machine = bond_state._machine(s.machineId)
    made: bool = s.attestation < m.attestations
    assert not made or bond_state.attestedRelease[s.machineId][s.attestation] != s.release, "not lying"
    self._slash(s.machineId, 2, msg.sender)


@external
@nonreentrant
def slashFor(machineId: bytes32, prover: address) -> uint256:
    """
    @notice Slashes the whole bond of a machine on a verdict the caller received,
            crediting half to `prover` and spreading the rest over the other
            active bonds, or burning it when there are none.
    @param machineId The machine slashed.
    @param prover The account credited with half the bond.
    @return The bond slashed.
    @dev From the TPM challenge, the endorsement key of the machine then
         registers under a new id. Reverts if the caller is not the
         settlement, the registry or the TPM challenge, if the
         machine is unknown or neither active nor exiting, or if `prover` is
         the zero address.
    """
    assert bond_state._slasher(msg.sender), "not slasher"
    if bond_state._tpm_verdict(msg.sender):
        # Not genuine: the key under this id was never its TPM, so the
        # endorsement key moves on to a fresh id (review B10).
        ek: bytes32 = bond_state.ekOf[machineId]
        bond_state.ekGeneration[ek] += 1
    return self._slash(machineId, 3, prover)


@external
@nonreentrant
def forfeit(losers: DynArray[bytes32, 5], each: uint256, winners: DynArray[address, 5]) -> uint256:
    """
    @notice Takes the seat of `each` from every loser: the part locked now, and the
            part it still owes as debt taken when its bond frees (review
            J1). Credits an equal share of what is taken now to every
            winner, and spreads the remainder over the active bonds, or
            burns it if none. A loser that is slashed or
            closed gives nothing. The seats of the losers are released by
            this call, not by `unseat`.
    @param losers The machines that lost.
    @param each The most taken from each loser.
    @param winners The accounts sharing the amount taken.
    @return The total taken.
    @dev Reverts if the caller is not the jury.
    """
    assert bond_state._is_jury(msg.sender), "not locker"
    taken: uint256 = 0
    for m: bytes32 in losers:
        taken += self._forfeit_seat(m, each)
    if taken == 0:
        return 0
    share: uint256 = 0
    if len(winners) != 0:
        share = taken // len(winners)
    for w: address in winners:
        bond_reward._credit(w, share)
    bond_reward._distribute(taken - share * len(winners))
    return taken


@external
@nonreentrant
def settleOwing(machineId: bytes32):
    """
    @notice Pays what a machine owes its jury seats from its free bond, then
            takes its debt from forfeited seats and spreads it over the
            active bonds. Anyone may call it.
    @param machineId The machine.
    """
    taken: uint256 = self._settle(machineId)
    if taken != 0:
        bond_reward._distribute(taken)


@internal
@pure
def _r_bad_signature(ok: bool):
    """
    @dev Reverts with "bad signature" unless ok.
    """
    assert ok, "bad signature"
