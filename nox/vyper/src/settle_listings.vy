# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_listings
@notice What a bonded machine offers: signed as a LISTING statement by its
        operator and backed by stake locked from its bond for as long as
        the listing, or any order open against it, lasts.
"""

from . import INoxMachineBond

TAG_LISTING: constant(bytes32) = keccak256("NONOS.nox.listing.v1")
STATEMENT_LISTING: constant(uint8) = 1
FREE: constant(uint8) = 0
PAID: constant(uint8) = 1
PER_USE: constant(uint8) = 2
ESCROWED: constant(uint8) = 3


struct Listing:
    kind: uint8
    priceModel: uint8
    unit: bytes32
    price: uint256
    payout: address
    contentHash: bytes32
    claimHash: bytes32
    stake: uint256
    salt: bytes32


struct Entry:
    machineId: bytes32
    listing: Listing
    active: bool
    stakeLocked: bool
    open: uint32


bond: public(immutable(INoxMachineBond))
listings: HashMap[bytes32, Entry]

# Emitted when a listing is created.
event Listed:
    listingId: indexed(bytes32)
    machineId: indexed(bytes32)
    kind: uint8
    priceModel: uint8
    price: uint256
    payout: address

# Emitted when a listing becomes inactive.
event Delisted:
    listingId: indexed(bytes32)


@deploy
def __init__(bond_: INoxMachineBond):
    self._r_zero_address(bond_.address != empty(address))
    bond = bond_


@external
@nonreentrant
def list(l: Listing, s: INoxMachineBond.Statement, sig: Bytes[96]) -> bytes32:
    """
    @notice Creates a listing for a bonded machine from its signed LISTING
            statement and locks the stake of the listing in the bond of the machine.
    @param l The listing terms.
    @param s The statement; its subject is the listing id and its body the hash
             of l.
    @param sig The signature over s, checked by the bond.
    @return The listing id, derived from the chain, this contract, the machine,
            l.contentHash and l.salt.
    @dev Reverts if the listing id exists, the price model or kind is out of
         range, the payout is the zero address, the stake is below the bond
         seat lock, or the statement does not match, names an inactive machine,
         is not under the machine current release and newest attestation, or
         fails the signature check of the bond.
    """
    lid: bytes32 = keccak256(abi_encode(TAG_LISTING, chain.id, self, s.machineId, l.contentHash, l.salt))
    assert self.listings[lid].machineId == empty(bytes32), "listing exists"
    assert l.priceModel <= ESCROWED and l.kind != 0 and l.kind <= 4, "bad listing"
    self._r_zero_address(l.payout != empty(address))
    assert l.stake >= staticcall bond.seatLock(), "stake too small"
    self._check_statement(s, sig, STATEMENT_LISTING, lid, keccak256(abi_encode(l)))
    extcall bond.lock(s.machineId, l.stake)
    self.listings[lid] = Entry(machineId=s.machineId, listing=l, active=True, stakeLocked=True, open=0)
    log Listed(listingId=lid, machineId=s.machineId, kind=l.kind, priceModel=l.priceModel, price=l.price, payout=l.payout)
    return lid


@external
@nonreentrant
def delist(lid: bytes32):
    """
    @notice Deactivates a listing. Its stake is unlocked once no order or
            challenge is open against it.
    @param lid The listing id.
    @dev Reverts if the listing is unknown, the caller is not the machine
         operator, or the listing is already inactive.
    """
    e: Entry = self._entry(lid)
    assert msg.sender == staticcall bond.operatorOf(e.machineId), "not operator"
    assert e.active, "wrong state"
    self._close(lid)


@external
@view
def listingOf(lid: bytes32) -> Entry:
    """
    @notice The stored entry of a listing, empty if unknown.
    @param lid The listing id.
    @return The entry.
    """
    return self.listings[lid]


@internal
@view
def _check_statement(s: INoxMachineBond.Statement, sig: Bytes[96], kind: uint8, subject: bytes32, body: bytes32):
    # The machine must be active and say it runs the release it is attested
    # to now, under its newest attestation.
    self._r_bad_statement(s.kind == kind and s.subject == subject and s.body == body)
    self._r_machine_inactive(staticcall bond.isActive(s.machineId))
    m: INoxMachineBond.Machine = staticcall bond.machineOf(s.machineId)
    self._r_bad_statement(s.release == m.release and convert(s.attestation, uint256) + 1 == convert(m.attestations, uint256))
    self._r_bad_statement(staticcall bond.verifyStatement(s, sig))


@internal
@view
def _entry(lid: bytes32) -> Entry:
    e: Entry = self.listings[lid]
    assert e.machineId != empty(bytes32), "unknown listing"
    return e


@internal
@view
def _usable(lid: bytes32, price_model: uint8) -> Entry:
    e: Entry = self._entry(lid)
    self._r_machine_inactive(e.active and staticcall bond.isActive(e.machineId))
    assert e.listing.priceModel == price_model, "wrong price model"
    return e


@internal
def _close(lid: bytes32):
    # Delists, and frees the stake once nothing open still rests on it.
    if self.listings[lid].active:
        self.listings[lid].active = False
        log Delisted(listingId=lid)
    e: Entry = self.listings[lid]
    if e.open == 0 and e.stakeLocked:
        self.listings[lid].stakeLocked = False
        extcall bond.unlock(e.machineId, e.listing.stake)


@internal
def _open(lid: bytes32):
    self.listings[lid].open += 1


@internal
def _settle_open(lid: bytes32):
    self.listings[lid].open -= 1
    if not self.listings[lid].active:
        self._close(lid)


@internal
def _forfeit_listing(lid: bytes32):
    # A lost score challenge: the stake went with the slash, the listing ends.
    self.listings[lid].open -= 1
    self.listings[lid].stakeLocked = False
    if self.listings[lid].active:
        self.listings[lid].active = False
        log Delisted(listingId=lid)


@internal
@view
def _jury_ready():
    """New jury work starts only while the jury minimum holds (review J2)."""
    assert staticcall bond.juryReady(), "too few machines"


@internal
@pure
def _r_bad_statement(ok: bool):
    """
    @dev Reverts with "bad statement" unless ok.
    """
    assert ok, "bad statement"


@internal
@pure
def _r_machine_inactive(ok: bool):
    """
    @dev Reverts with "machine inactive" unless ok.
    """
    assert ok, "machine inactive"


@internal
@pure
def _r_zero_address(ok: bool):
    """
    @dev Reverts with "zero address" unless ok.
    """
    assert ok, "zero address"
