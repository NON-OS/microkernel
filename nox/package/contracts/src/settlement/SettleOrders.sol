// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {SettleListings} from "./SettleListings.sol";
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";

/// @notice Purchases. A paid install settles at once; an escrowed one is
/// held until the buyer confirms, the delivery window passes, or a jury
/// decides a contest.
abstract contract SettleOrders is SettleListings {
    uint8 internal constant ORDER_PAID = 1;
    uint8 internal constant ORDER_REFUNDED = 2;

    function buy(bytes32 listingId, uint256 maxPrice)
        external
        nonReentrant
        whenNotPaused
        returns (bytes32 orderId)
    {
        Entry storage e = _usable(listingId, PAID);
        uint256 price = e.listing.price;
        orderId = _order(listingId, price, maxPrice, false);
        orders[orderId].state = OrderState.Paid;
        _settle(orderId, price, e.listing.payout, e.listing.payout);
        emit OrderClosed(orderId, ORDER_PAID);
    }

    function buyEscrowed(bytes32 listingId, uint256 maxPrice)
        external
        nonReentrant
        whenNotPaused
        returns (bytes32 orderId)
    {
        require(bond.juryReady(), "too few machines");
        Entry storage e = _usable(listingId, ESCROWED);
        orderId = _order(listingId, e.listing.price, maxPrice, true);
        Order storage o = orders[orderId];
        o.state = OrderState.Held;
        o.heldUntil = uint64(block.timestamp) + DELIVERY_WINDOW;
        ++e.open;
    }

    function confirm(bytes32 orderId) external {
        Order storage o = orders[orderId];
        if (msg.sender != o.buyer) revert NotBuyer();
        if (o.state != OrderState.Held) revert WrongState();
        _payOrder(orderId, o);
    }

    function collect(bytes32 orderId) external {
        Order storage o = orders[orderId];
        if (o.state != OrderState.Held) revert WrongState();
        if (block.timestamp < o.heldUntil) revert TooEarly();
        _payOrder(orderId, o);
    }

    function orderOf(bytes32 orderId) external view returns (Order memory) {
        return orders[orderId];
    }

    function _order(bytes32 listingId, uint256 price, uint256 maxPrice, bool escrowed)
        private
        returns (bytes32 orderId)
    {
        if (price > maxPrice) revert PriceAbove(price, maxPrice);
        orderId = Ids.order(address(this), msg.sender, listingId, orderNonce[msg.sender]++);
        Order storage o = orders[orderId];
        o.listingId = listingId;
        o.buyer = msg.sender;
        o.price = price;
        if (price != 0) {
            _hold(price);
            NoxFlow.pull(nox, msg.sender, price);
        }
        emit Purchased(orderId, listingId, msg.sender, price, escrowed);
    }

    function _payOrder(bytes32 orderId, Order storage o) internal {
        Entry storage e = listings[o.listingId];
        o.state = OrderState.Paid;
        if (o.price != 0) _settle(orderId, o.price, e.listing.payout, e.listing.payout);
        _settleOpen(o.listingId, e);
        emit OrderClosed(orderId, ORDER_PAID);
    }

    function _refundOrder(bytes32 orderId, Order storage o) internal {
        Entry storage e = listings[o.listingId];
        o.state = OrderState.Refunded;
        if (o.price != 0) _refund(o.buyer, o.price);
        _settleOpen(o.listingId, e);
        emit OrderClosed(orderId, ORDER_REFUNDED);
    }
}
