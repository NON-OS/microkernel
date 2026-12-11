# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_channels
@notice Pay-per-use channels as the meter drives them: a prefunded deposit,
        cumulative vouchers signed by the payer (EIP-712), settled by anyone,
        closed by anyone after expiry plus a day of grace, the rest refunded.
"""

import channel_vouchers
import nox_flow
import settle_ledger
import settle_listings

uses: nox_flow
uses: settle_ledger
uses: settle_listings

TAG_CHANNEL: constant(bytes32) = keccak256("NONOS.nox.channel.v1")
GRACE: constant(uint256) = 86400
MAX_BATCH: constant(uint256) = 64


struct Channel:
    payer: address
    payee: address
    reclaimTo: address
    expiry: uint64
    openNonce: uint64
    closed: bool
    listingId: bytes32
    deposited: uint256
    settled: uint256


channels: HashMap[bytes32, Channel]
openNonce: public(HashMap[address, uint64])

# Emitted when a channel is opened.
event ChannelOpened:
    channelId: indexed(bytes32)
    payer: indexed(address)
    payee: indexed(address)
    listingId: bytes32
    amount: uint256
    expiry: uint64
    openNonce: uint64
    reclaimTo: address

# Emitted when the deposit of a channel is increased.
event ChannelToppedUp:
    channelId: indexed(bytes32)
    deposited: uint256

# Emitted for each voucher that pays the payee of a channel.
event ChannelSettled:
    channelId: indexed(bytes32)
    cumulative: uint256
    paid: uint256

# Emitted when a channel is closed and its rest refunded.
event ChannelClosed:
    channelId: indexed(bytes32)
    refunded: uint256


@external
@nonreentrant
def open(payee: address, lid: bytes32, amount: uint256, expiry: uint64, reclaim_to: address) -> bytes32:
    """
    @notice Opens a pay-per-use channel from the caller to a payee and pulls the
            deposit into escrow. If lid names a listing, it must be an active
            PER_USE listing whose payout is the payee.
    @param payee The address vouchers pay.
    @param lid The listing id, or an id with no listing.
    @param amount The deposit.
    @param expiry the expiry time of the channel.
    @param reclaim_to The address credited the unsettled rest on close.
    @return The channel id.
    @dev Reverts if payee or reclaim_to is the zero address, expiry is not more
         than one day ahead, the listing exists but is not usable as PER_USE or
         pays another address, amount is zero, held funds would exceed the cap,
         or the token pull fails.
    """
    assert payee != empty(address) and reclaim_to != empty(address), "zero address"
    assert convert(expiry, uint256) > block.timestamp + GRACE, "bad expiry"
    if settle_listings.listings[lid].machineId != empty(bytes32):
        e: settle_listings.Entry = settle_listings._usable(lid, settle_listings.PER_USE)
        assert payee == e.listing.payout, "payee mismatch"
    nonce: uint64 = self.openNonce[msg.sender]
    self.openNonce[msg.sender] = nonce + 1
    cid: bytes32 = keccak256(abi_encode(TAG_CHANNEL, chain.id, self, msg.sender, payee, lid, nonce))
    self.channels[cid] = Channel(payer=msg.sender, payee=payee, reclaimTo=reclaim_to, expiry=expiry,
        openNonce=nonce, closed=False, listingId=lid, deposited=amount, settled=0)
    settle_ledger._hold(amount)
    nox_flow.pull(msg.sender, amount)
    log ChannelOpened(channelId=cid, payer=msg.sender, payee=payee, listingId=lid, amount=amount,
        expiry=expiry, openNonce=nonce, reclaimTo=reclaim_to)
    return cid


@external
@nonreentrant
def topUp(cid: bytes32, amount: uint256):
    """
    @notice Adds to the deposit of a channel, pulled from the caller.
    @param cid The channel id.
    @param amount The amount to add.
    @dev Reverts if the channel is unknown, closed or past its expiry, amount is
         zero, held funds would exceed the cap, or the token pull fails.
    """
    c: Channel = self._channel(cid)
    self._r_wrong_state(not c.closed and block.timestamp < convert(c.expiry, uint256))
    self.channels[cid].deposited = c.deposited + amount
    settle_ledger._hold(amount)
    nox_flow.pull(msg.sender, amount)
    log ChannelToppedUp(channelId=cid, deposited=c.deposited + amount)


@external
@nonreentrant
def settle(vs: DynArray[channel_vouchers.Voucher, MAX_BATCH], sigs: DynArray[Bytes[65], MAX_BATCH]):
    """
    @notice Settles a batch of cumulative vouchers signed by their payers. Each
            voucher pays its payee the amount above what the channel has
            settled, less the fee. A valid voucher at or below the settled amount
            is skipped, so a retried batch does not revert. Anyone can call it.
    @param vs The vouchers.
    @param sigs The payers' signatures, one per voucher.
    @dev Reverts if the lengths differ or any voucher is invalid: unknown or
         closed channel, past expiry plus grace, payer, payee, listing or expiry
         not those of the channel, cumulative above the deposit, unit not the
         those of listing, or a signature not from the payer.
    """
    self._r_bad_voucher(len(vs) == len(sigs))
    for i: uint256 in range(MAX_BATCH):
        if i == len(vs):
            break
        v: channel_vouchers.Voucher = vs[i]
        c: Channel = self.channels[v.channelId]
        self._r_bad_voucher(self._valid(c, v, sigs[i]))
        if v.cumulative <= c.settled:
            continue
        paid: uint256 = v.cumulative - c.settled
        self.channels[v.channelId].settled = v.cumulative
        settle_ledger._settle(v.channelId, paid, c.payee, c.payee, empty(address))
        log ChannelSettled(channelId=v.channelId, cumulative=v.cumulative, paid=paid)


@external
@nonreentrant
def close(cid: bytes32):
    """
    @notice Closes a channel one day after its expiry and credits the unsettled
            deposit to its reclaim address. Anyone can call it.
    @param cid The channel id.
    @dev Reverts if the channel is unknown or closed, or the day of grace after
         expiry has not passed.
    """
    c: Channel = self._channel(cid)
    self._r_wrong_state(not c.closed)
    assert block.timestamp >= convert(c.expiry, uint256) + GRACE, "too early"
    self.channels[cid].closed = True
    rest: uint256 = c.deposited - c.settled
    if rest != 0:
        settle_ledger._refund(c.reclaimTo, rest)
    log ChannelClosed(channelId=cid, refunded=rest)


@internal
@view
def _valid(c: Channel, v: channel_vouchers.Voucher, sig: Bytes[65]) -> bool:
    if c.payer == empty(address) or c.closed:
        return False
    if block.timestamp >= convert(c.expiry, uint256) + GRACE:
        return False
    if v.payer != c.payer or v.payee != c.payee or v.listingId != c.listingId:
        return False
    if v.expiry != c.expiry or v.cumulative > c.deposited:
        return False
    e: settle_listings.Entry = settle_listings.listings[c.listingId]
    if e.machineId != empty(bytes32) and v.unit != e.listing.unit:
        return False
    return channel_vouchers.signer(v, sig) == c.payer


@internal
@view
def _channel(cid: bytes32) -> Channel:
    c: Channel = self.channels[cid]
    assert c.payer != empty(address), "unknown channel"
    return c


@internal
@pure
def _r_bad_voucher(ok: bool):
    """
    @dev Reverts with "bad voucher" unless ok.
    """
    assert ok, "bad voucher"


@internal
@pure
def _r_wrong_state(ok: bool):
    """
    @dev Reverts with "wrong state" unless ok.
    """
    assert ok, "wrong state"
