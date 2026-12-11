# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_orders
@notice Purchases. A paid install settles at once; an escrowed one is held
        until its buyer confirms or the delivery window passes. The buyer of
        an order is a role in that order only, not a privilege.
"""

import nox_flow
import settle_ledger
import settle_listings

uses: nox_flow
uses: settle_ledger
uses: settle_listings

TAG_ORDER: constant(bytes32) = keccak256("NONOS.nox.order.v1")
DELIVERY_WINDOW: constant(uint256) = 259200
ORDER_PAID: constant(uint8) = 1
ORDER_REFUNDED: constant(uint8) = 2

# OrderState: None, Held, Contested, Paid, Refunded (abi/NOX_WORK_V1.md).
HELD: constant(uint8) = 1
CONTESTED: constant(uint8) = 2
PAID: constant(uint8) = 3
REFUNDED: constant(uint8) = 4


struct Order:
    listingId: bytes32
    buyer: address
    heldUntil: uint64
    state: uint8
    price: uint256


orders: HashMap[bytes32, Order]
order_nonce: HashMap[address, uint256]

event Purchased:
    orderId: indexed(bytes32)
    listingId: indexed(bytes32)
    buyer: indexed(address)
    price: uint256
    escrowed: bool

event OrderClosed:
    orderId: indexed(bytes32)
    outcome: uint8


@external
@nonreentrant
def buy(lid: bytes32, max_price: uint256) -> bytes32:
    e: settle_listings.Entry = settle_listings._usable(lid, settle_listings.PAID)
    oid: bytes32 = self._order(lid, e.listing.price, max_price, False)
    self.orders[oid].state = PAID
    if e.listing.price != 0:
        settle_ledger._settle(oid, e.listing.price, e.listing.payout, e.listing.payout, empty(address))
    log OrderClosed(orderId=oid, outcome=ORDER_PAID)
    return oid


@external
@nonreentrant
def buyEscrowed(lid: bytes32, max_price: uint256) -> bytes32:
    e: settle_listings.Entry = settle_listings._usable(lid, settle_listings.ESCROWED)
    oid: bytes32 = self._order(lid, e.listing.price, max_price, True)
    self.orders[oid].state = HELD
    self.orders[oid].heldUntil = convert(block.timestamp + DELIVERY_WINDOW, uint64)
    settle_listings._open(lid)
    return oid


@external
@nonreentrant
def confirm(oid: bytes32):
    assert msg.sender == self.orders[oid].buyer, "not buyer"
    assert self.orders[oid].state == HELD, "wrong state"
    self._pay_order(oid)


@external
@nonreentrant
def collect(oid: bytes32):
    assert self.orders[oid].state == HELD, "wrong state"
    assert block.timestamp >= convert(self.orders[oid].heldUntil, uint256), "too early"
    self._pay_order(oid)


@external
@view
def orderOf(oid: bytes32) -> Order:
    return self.orders[oid]


@internal
def _order(lid: bytes32, price: uint256, max_price: uint256, escrowed: bool) -> bytes32:
    assert price <= max_price, "price above"
    oid: bytes32 = keccak256(abi_encode(TAG_ORDER, chain.id, self, msg.sender, lid, self.order_nonce[msg.sender]))
    self.order_nonce[msg.sender] += 1
    self.orders[oid] = Order(listingId=lid, buyer=msg.sender, heldUntil=0, state=0, price=price)
    if price != 0:
        settle_ledger._hold(price)
        nox_flow.pull(msg.sender, price)
    log Purchased(orderId=oid, listingId=lid, buyer=msg.sender, price=price, escrowed=escrowed)
    return oid


@internal
def _pay_order(oid: bytes32):
    o: Order = self.orders[oid]
    self.orders[oid].state = PAID
    if o.price != 0:
        payout: address = settle_listings.listings[o.listingId].listing.payout
        settle_ledger._settle(oid, o.price, payout, payout, empty(address))
    settle_listings._settle_open(o.listingId)
    log OrderClosed(orderId=oid, outcome=ORDER_PAID)


@internal
def _refund_order(oid: bytes32):
    o: Order = self.orders[oid]
    self.orders[oid].state = REFUNDED
    if o.price != 0:
        settle_ledger._refund(o.buyer, o.price)
    settle_listings._settle_open(o.listingId)
    log OrderClosed(orderId=oid, outcome=ORDER_REFUNDED)
