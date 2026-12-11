# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The machine bond state
@notice Everything the bond is told at deployment stays as it was: the
        settlement, the jury, the registry and up to three other
        clients that may lock, the TPM challenge contract, the minimum
        bond, and the cap on bonded NOX, which doubles each year from its
        start to its ceiling by time alone. A release counts while the
        registry reports it reproduced under the anchor the machine named;
        the up to four genesis releases named at deployment count, with no
        anchor, for GENESIS_PERIOD only, so the first machines can bond and
        attest the releases after them.
"""

from ethereum.ercs import IERC20
uses: (bond_reward, bond_draw)
import bond_reward
import bond_draw

interface Registry:
    def reproduced(anchorId: bytes32, digest: bytes32) -> bool: view

struct Posture:
    registryRoot: bytes32
    releaseSet: bytes32
    dmaVendor: uint8
    dmaEnforcing: bool
    unconfinedGrants: uint32
    identityDevices: uint32

interface QuoteCheck:
    def check(akX: bytes32, akY: bytes32, release: bytes32, challenge: bytes32, posture: Posture,
              quote: Bytes[256], sigR: bytes32, sigS: bytes32) -> bool: view

# keccak256 of the runtime code of NoxQuoteCheck under the pinned compiler
# (compiler.lock); tests/test_bond.py recompiles it and compares.
QUOTE_CHECK_CODEHASH: constant(bytes32) = 0x8573c1c4738a62cdde633cebc6399c1885e56648fb99ef06eba59d84bbc5165a

UNREGISTERED: constant(uint8) = 0
ACTIVE: constant(uint8) = 1
EXITING: constant(uint8) = 2
CLOSED: constant(uint8) = 3
SLASHED: constant(uint8) = 4
EXIT_DELAY: constant(uint64) = 21 * 86400
# How long new bond waits before it weighs in the jury draw.
WARMUP: constant(uint64) = 7 * 86400
YEAR: constant(uint256) = 31536000
RELEASE_TAG: constant(bytes32) = keccak256("NONOS.nox.release.v1")
MAX_CLIENTS: constant(uint256) = 4
MAX_GENESIS: constant(uint256) = 4
# How long the releases named at deployment count without the registry:
# time for the first machines to bond and attest the releases after them.
GENESIS_PERIOD: public(constant(uint256)) = 180 * 86400

struct Machine:
    operator: address
    slot: uint32
    attestations: uint32
    status: uint8
    exitAt: uint64
    owner: address
    akX: bytes32
    akY: bytes32
    release: bytes32
    bond: uint256
    locked: uint256
    rewardDebt: uint256

# Emitted when a machine bond or locked amount changes after registration.
event BondChanged:
    machineId: indexed(bytes32)
    bond: uint256
    locked: uint256

settlement: public(immutable(address))  # paired: the settlement that locks and slashes
jury: public(immutable(address))  # paired: the jury that locks and forfeits
registry: public(immutable(Registry))  # paired: the release registry, also a client
# Paired: the jury client that asks whether a machine runs in a genuine TPM
# and slashes one that does not.
tpmChallenge: public(immutable(address))
quoteCheck: public(immutable(QuoteCheck))
clients: public(immutable(address[MAX_CLIENTS]))  # paired: the registry, then up to three other clients that lock
genesisReleases: public(immutable(bytes32[MAX_GENESIS]))
minBond: public(immutable(uint256))
genesis: public(immutable(uint256))
capStart: public(immutable(uint256))
capCeiling: public(immutable(uint256))

totalBonded: public(uint256)
slots: public(uint32)
machines: HashMap[bytes32, Machine]
# The endorsement key hash each machine id was derived from, and how many
# times a TPM jury found the key registered under it not genuine (B10).
ekOf: HashMap[bytes32, bytes32]
ekGeneration: HashMap[bytes32, uint256]
machineAtSlot: public(HashMap[uint32, bytes32])
attestedRelease: public(HashMap[bytes32, HashMap[uint32, bytes32]])
anchorOf: public(HashMap[bytes32, HashMap[uint32, bytes32]])
warming: public(HashMap[bytes32, uint256])
warmAt: public(HashMap[bytes32, uint64])
# Each machine as it stood when the current epoch began, for the jury
# draw (review J1): free bond in bits 0..95, the seats reserved on it in
# this epoch in 96..191, the tag of the epoch (its number plus one) in
# 192..223 and the status in 224..231. Written before any change of the
# status, bond, locks or owing of the machine in a later epoch than it records.
start: HashMap[bytes32, uint256]
# Seat bond a machine still owes: the part of a jury seat its free bond
# could not lock when it was seated (bits 0..95), and the part of a
# forfeited seat not yet taken (debt, bits 96..191).
owing: HashMap[bytes32, uint256]


@deploy
def __init__(settlement_: address, jury_: address, registry_: address,
             quote_check: address,
             clients_: DynArray[address, MAX_CLIENTS - 1],
             genesis_releases: DynArray[bytes32, MAX_GENESIS], min_bond: uint256,
             cap_start: uint256, cap_ceiling: uint256, tpm_challenge: address):
    self._r_zero_address(settlement_ != empty(address))
    self._r_zero_address(jury_ != empty(address) and registry_ != empty(address))
    assert min_bond != 0 and cap_start != 0 and cap_start <= cap_ceiling, "bad parameters"
    # The bond trusts the answer of the quote check, so it takes only the
    # contract whose code is NoxQuoteCheck, byte for byte.
    assert quote_check.codehash == QUOTE_CHECK_CODEHASH, "quote check"
    quoteCheck = QuoteCheck(quote_check)
    settlement = settlement_
    jury = jury_
    registry = Registry(registry_)
    c: address[MAX_CLIENTS] = [registry_, empty(address), empty(address), empty(address)]
    for i: uint256 in range(MAX_CLIENTS - 1):
        if i == len(clients_):
            break
        self._r_zero_address(clients_[i] != empty(address))
        c[i + 1] = clients_[i]
    clients = c
    g: bytes32[MAX_GENESIS] = empty(bytes32[MAX_GENESIS])
    for i: uint256 in range(MAX_GENESIS):
        if i == len(genesis_releases):
            break
        assert genesis_releases[i] != empty(bytes32), "zero release"
        g[i] = genesis_releases[i]
    genesisReleases = g
    minBond = min_bond
    genesis = block.timestamp
    capStart = cap_start
    capCeiling = cap_ceiling
    tpmChallenge = tpm_challenge


@internal
@view
def _locker(who: address) -> bool:
    # The jury holds seats through seat and unseat, not lock and unlock.
    return who != empty(address) and (who == settlement or who in clients)


@internal
@view
def _slasher(who: address) -> bool:
    """Who may slash: the settlement, the registry and the TPM challenge,
    each on a verdict it received. Not the jury, which delivers verdicts,
    and not the other clients, which lock and unlock only; a permission no
    code exercises is not granted."""
    return who != empty(address) and (who == settlement or who == registry.address
                                      or who == tpmChallenge)


@internal
def _free_key(mid: bytes32):
    """The machine is SLASHED or CLOSED: its endorsement key registers
    under a fresh id from now on (review B13). One key still holds one
    live id, as a key only moves when its id leaves for good."""
    self.ekGeneration[self.ekOf[mid]] += 1


@internal
@view
def _tpm_verdict(who: address) -> bool:
    """A slash from `who` carries a not-genuine TPM verdict (review B10)."""
    return who != empty(address) and who == tpmChallenge


@internal
@view
def _is_jury(who: address) -> bool:
    return who == jury


@internal
@view
def _machine(mid: bytes32) -> Machine:
    m: Machine = self.machines[mid]
    assert m.status != UNREGISTERED, "unknown machine"
    return m


@internal
@pure
def _release_id(image: bytes32, release_set: bytes32) -> bytes32:
    """The identity of a release: the image the TPM measured and the set of
    capsules it runs (src/security/attest_registry/release_set.rs). The
    registry accepts, and the genesis list names, these ids; a machine
    whose quote binds another capsule set names another release."""
    return keccak256(abi_encode(RELEASE_TAG, image, release_set))


@internal
@view
def _accepted(anchor: bytes32, release: bytes32) -> bool:
    """A release counts when the registry reports it reproduced under the
    anchor named, or, named with no anchor, when it is a genesis release
    and GENESIS_PERIOD has not passed."""
    if anchor == empty(bytes32):
        return (release != empty(bytes32) and release in genesisReleases
                and block.timestamp < genesis + GENESIS_PERIOD)
    return staticcall registry.reproduced(anchor, release)


@internal
@view
def _live(mid: bytes32, n: uint32) -> bool:
    """Attestation `n` of machine `mid` names a release that counts now."""
    return self._accepted(self.anchorOf[mid][n], self.attestedRelease[mid][n])


@internal
@view
def _within_cap(added: uint256):
    # Cap.capAt_eq: min(ceiling, start * 2^years) without overflow.
    d: uint256 = (block.timestamp - genesis) // YEAR
    cap: uint256 = capCeiling
    if capStart <= capCeiling >> d:
        cap = capStart << d
    assert self.totalBonded + added <= cap, "over cap"


@internal
@view
def _owed() -> uint256:
    """Every token the bond owes: bonds, credits, reserved and carried."""
    return (self.totalBonded + bond_reward.totalCredit + bond_reward.reserved
            + bond_reward.undistributed)


@internal
@view
def _solvent(token: address) -> bool:
    """The bond holds at least what it owes. NOX must be a plain fixed-supply
    ERC-20; a token whose balances move without a transfer could break this,
    and then no new bond is taken."""
    return staticcall IERC20(token).balanceOf(self) >= self._owed()


@internal
def _harvest(mid: bytes32):
    m: Machine = self.machines[mid]
    bond_reward._harvest(m.owner, m.bond, m.rewardDebt, m.status == ACTIVE)


@internal
def _rebase(mid: bytes32):
    m: Machine = self.machines[mid]
    self.machines[mid].rewardDebt = bond_reward._debt(m.bond, m.status == ACTIVE)


@internal
def _weigh_in(mid: bytes32, amount: uint256):
    """New bond joins the slash-share base at once and the draw only after
    WARMUP, so a bond added just before a draw buys no seat. Bond whose
    warmup has passed is warmed first: new bond never delays it."""
    bond_reward.totalActiveBond += amount
    if block.timestamp >= convert(self.warmAt[mid], uint256):
        self.warming[mid] = 0
    self.warming[mid] += amount
    self.warmAt[mid] = convert(block.timestamp, uint64) + WARMUP


@internal
def _weigh_out(mid: bytes32):
    """Takes all the bond of an active machine out of the slash-share base,
    warm or not; the draw follows at the next _sync."""
    m: Machine = self.machines[mid]
    bond_reward.totalActiveBond -= m.bond
    self.warming[mid] = 0


AMOUNT_MAX: constant(uint256) = 2**96 - 1
TAG_MAX: constant(uint256) = 2**32 - 1


@internal
@view
def _seat_owed(mid: bytes32) -> uint256:
    return self.owing[mid] & AMOUNT_MAX


@internal
@view
def _seat_debt(mid: bytes32) -> uint256:
    return (self.owing[mid] >> 96) & AMOUNT_MAX


@internal
def _set_owing(mid: bytes32, owed: uint256, debt: uint256):
    self._r_amount(owed <= AMOUNT_MAX and debt <= AMOUNT_MAX)
    self.owing[mid] = owed | (debt << 96)


@internal
@view
def _free_now(mid: bytes32) -> uint256:
    """Bond neither locked nor owed to a seat."""
    m: Machine = self.machines[mid]
    held: uint256 = m.locked + self._seat_owed(mid) + self._seat_debt(mid)
    if held >= m.bond:
        return 0
    return m.bond - held


@internal
def _touch(mid: bytes32):
    """Record the machine as it stands, once per epoch, before it changes."""
    w: uint256 = self.start[mid]
    t: uint256 = bond_draw._tag()
    if (w >> 192) & TAG_MAX < t:
        free: uint256 = self._free_now(mid)
        self._r_amount(free <= AMOUNT_MAX)
        status: uint256 = convert(self.machines[mid].status, uint256)
        self.start[mid] = free | (t << 192) | (status << 224)


@internal
@view
def _drawable(mid: bytes32, seat: uint256) -> bool:
    """The machine may take a seat of `seat` in this epoch: active when the
    epoch began, on a release that counts now, with free bond at the epoch
    start covering the seats reserved on it in this epoch and this one."""
    w: uint256 = self.start[mid]
    status: uint8 = self.machines[mid].status
    free: uint256 = self._free_now(mid)
    seated: uint256 = 0
    if (w >> 192) & TAG_MAX >= bond_draw._tag():
        status = convert((w >> 224) & 255, uint8)
        free = w & AMOUNT_MAX
        seated = (w >> 96) & AMOUNT_MAX
    if status != ACTIVE:
        return False
    if not self._live(mid, self.machines[mid].attestations - 1):
        return False
    return free >= seated + seat


# Review J2: a draw weight counts at most DRAW_CAP_MULT times the minimum
# bond, and only while the machine could take a seat: active, free bond at
# least the seat lock, warmed bond at least the minimum bond, its latest
# release counting. Every counted weight is then in [minBond, 6 minBond],
# so with MIN_JURY_MACHINES or more counted no machine holds more than
# 6 / (6 + 24) = 1/5 of the draw.
DRAW_CAP_MULT: constant(uint256) = 6
# Twice the draw weight each machine has in the tree now (live, not epoch
# start), plus 1 while it is counted in the genesis class.
drawn: HashMap[bytes32, uint256]
# The tag of the epoch (bond_draw._tag) in which the machine was last
# recorded as a loss of draw weight. One machine is recorded once an
# epoch however often its weight falls and returns, so no machine takes
# more than itself out of the count the jury reads (review B-1).
downAt: HashMap[bytes32, uint256]


@internal
@view
def _draw_weight(mid: bytes32) -> uint256:
    """The weight the machine should have in the draw tree now."""
    m: Machine = self.machines[mid]
    if m.status != ACTIVE:
        return 0
    warmed: uint256 = m.bond - self.warming[mid]
    if warmed < minBond or self._free_now(mid) < minBond // 10:
        return 0
    if not self._live(mid, m.attestations - 1):
        return 0
    return min(warmed, DRAW_CAP_MULT * minBond)


@internal
@view
def _genesis(mid: bytes32) -> bool:
    """The latest attestation of the machine names a genesis release."""
    return self.anchorOf[mid][self.machines[mid].attestations - 1] == empty(bytes32)


@internal
def _sync(mid: bytes32):
    """Bring the draw tree, and the count of slots with weight, to the
    weight the machine should have now. Called after every change of its
    status, bond, warming, locks, owing or release, and by `prune`."""
    want: uint256 = self._draw_weight(mid)
    w: uint256 = self.drawn[mid]
    had: uint256 = w >> 1
    had_g: bool = w & 1 != 0
    want_g: bool = want != 0 and self._genesis(mid)
    if want == had and want_g == had_g:
        return
    slot: uint256 = convert(self.machines[mid].slot, uint256)
    if want > had:
        bond_draw._add(slot, want - had)
    elif want < had:
        bond_draw._sub(slot, had - want)
    moved: bool = want_g != had_g
    if had != 0 and (want == 0 or moved):
        lost: bool = want == 0 or want_g
        if lost:
            tag: uint256 = bond_draw._tag()
            if self.downAt[mid] == tag:
                lost = False
            else:
                self.downAt[mid] = tag
        bond_draw._leave(had_g, lost)
    if want != 0 and (had == 0 or moved):
        bond_draw._join(want_g)
    self.drawn[mid] = want << 1 | convert(want_g, uint256)


@internal
def _reserve(mid: bytes32, seat: uint256):
    """Count a seat taken in this epoch against the start bond of the machine."""
    self._touch(mid)
    w: uint256 = self.start[mid]
    seated: uint256 = ((w >> 96) & AMOUNT_MAX) + seat
    self._r_amount(seated <= AMOUNT_MAX)
    self.start[mid] = (w & ~(AMOUNT_MAX << 96)) | (seated << 96)


@internal
@pure
def _r_amount(ok: bool):
    """
    @dev Reverts with "amount" unless ok.
    """
    assert ok, "amount"


@internal
@pure
def _r_zero_address(ok: bool):
    """
    @dev Reverts with "zero address" unless ok.
    """
    assert ok, "zero address"
