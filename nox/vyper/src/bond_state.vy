# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The machine bond state
@notice Everything the bond is told at deployment stays as it was: the
        treasury, the settlement, the jury, the registry and up to three other
        clients that may lock, the TPM enrolment roots, the minimum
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
MAX_ROOTS: constant(uint256) = 4
MAX_GENESIS: constant(uint256) = 4
# How long the releases named at deployment count without the registry:
# time for the first machines to bond and attest the releases after them.
GENESIS_PERIOD: constant(uint256) = 180 * 86400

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

treasury: public(immutable(address))
settlement: public(immutable(address))  # paired: the settlement that locks and slashes
jury: public(immutable(address))  # paired: the jury that locks and forfeits
registry: public(immutable(Registry))  # paired: the release registry, also a client
quoteCheck: public(immutable(QuoteCheck))
clients: public(immutable(address[MAX_CLIENTS]))  # paired: the registry, then up to three other clients that lock
enrolRoots: public(immutable(bytes32[MAX_ROOTS]))
genesisReleases: public(immutable(bytes32[MAX_GENESIS]))
minBond: public(immutable(uint256))
genesis: public(immutable(uint256))
capStart: public(immutable(uint256))
capCeiling: public(immutable(uint256))

totalBonded: public(uint256)
slots: public(uint32)
machines: HashMap[bytes32, Machine]
machineAtSlot: public(HashMap[uint32, bytes32])
attestedRelease: public(HashMap[bytes32, HashMap[uint32, bytes32]])
anchorOf: public(HashMap[bytes32, HashMap[uint32, bytes32]])
warming: public(HashMap[bytes32, uint256])
warmAt: public(HashMap[bytes32, uint64])


@deploy
def __init__(treasury_: address, settlement_: address, jury_: address, registry_: address,
             quote_check: address,
             clients_: DynArray[address, MAX_CLIENTS - 1], roots: DynArray[bytes32, MAX_ROOTS],
             genesis_releases: DynArray[bytes32, MAX_GENESIS], min_bond: uint256,
             cap_start: uint256, cap_ceiling: uint256):
    assert treasury_ != empty(address) and settlement_ != empty(address), "zero address"
    assert jury_ != empty(address) and registry_ != empty(address), "zero address"
    assert min_bond != 0 and cap_start != 0 and cap_start <= cap_ceiling, "bad parameters"
    assert len(roots) != 0, "no roots"
    # The bond trusts the answer of the quote check, so it takes only the
    # contract whose code is NoxQuoteCheck, byte for byte.
    assert quote_check.codehash == QUOTE_CHECK_CODEHASH, "quote check"
    quoteCheck = QuoteCheck(quote_check)
    treasury = treasury_
    settlement = settlement_
    jury = jury_
    registry = Registry(registry_)
    c: address[MAX_CLIENTS] = [registry_, empty(address), empty(address), empty(address)]
    for i: uint256 in range(MAX_CLIENTS - 1):
        if i == len(clients_):
            break
        assert clients_[i] != empty(address), "zero address"
        c[i + 1] = clients_[i]
    clients = c
    r: bytes32[MAX_ROOTS] = empty(bytes32[MAX_ROOTS])
    for i: uint256 in range(MAX_ROOTS):
        if i == len(roots):
            break
        r[i] = roots[i]
    enrolRoots = r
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


@internal
@view
def _locker(who: address) -> bool:
    return who != empty(address) and (who == settlement or who == jury or who in clients)


@internal
@view
def _slasher(who: address) -> bool:
    """Who may slash: the settlement and the registry, each on a verdict it
    received. Not the jury, which delivers verdicts, and not the other
    clients, which lock and unlock only; a permission no code exercises is
    not granted."""
    return who != empty(address) and (who == settlement or who == registry.address)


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
    WARMUP, so a bond added just before a draw buys no seat."""
    bond_reward.totalActiveBond += amount
    self.warming[mid] += amount
    self.warmAt[mid] = convert(block.timestamp, uint64) + WARMUP


@internal
def _weigh_out(mid: bytes32):
    """Takes all of the bond of an active machine out, warm or not."""
    m: Machine = self.machines[mid]
    bond_draw._sub(convert(m.slot, uint256), m.bond - self.warming[mid])
    bond_reward.totalActiveBond -= m.bond
    self.warming[mid] = 0
