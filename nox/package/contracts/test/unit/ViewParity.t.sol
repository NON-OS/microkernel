// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The three struct views the OS reads word by word, in the exact
/// word order its readers take:
/// - listingOf (view 80): thirteen words, marketplace_abi verdict/
///   work_reading.rs WorkListing::from_words;
/// - orderOf (view 82): five words, the same file's WorkOrder, with Paid
///   as 3 (ORDER_PAID);
/// - machineOf (view 81): twelve words, the wallet's publish/views.rs and
///   intent/landed.rs, status fourth with Active as 1, owner sixth, bond
///   tenth.
/// A struct field moved, added or retyped changes a word here.
contract ViewParityTest is WorkFixture {
    function _words(bytes memory b) private pure returns (bytes32[] memory w) {
        w = new bytes32[](b.length / 32);
        for (uint256 i; i < w.length; ++i) {
            w[i] = bytes32(abi.decode(_slice(b, i * 32), (uint256)));
        }
    }

    function _slice(bytes memory b, uint256 at) private pure returns (bytes memory out) {
        out = new bytes(32);
        for (uint256 i; i < 32; ++i) {
            out[i] = b[at + i];
        }
    }

    function _n(uint256 v) private pure returns (bytes32) {
        return bytes32(v);
    }

    function _a(address a) private pure returns (bytes32) {
        return bytes32(uint256(uint160(a)));
    }

    function test_listingOfAndOrderOfAreTheWordsTheOsReads() public {
        Rig memory seller = registered(MIN_BOND);
        address payout = makeAddr("payout");
        address buyer = funded(makeAddr("buyer"), 100 ether);
        bytes32 id = listed(seller, listing(3, 1, 100 ether, payout, bytes32(0)));
        bytes32[] memory w = _words(abi.encode(work.listingOf(id)));
        assertEq(w.length, 13, "listingOf: thirteen words");
        assertEq(w[0], seller.machineId);
        assertEq(w[1], _n(3), "kind");
        assertEq(w[2], _n(1), "priceModel");
        assertEq(w[3], keccak256("NONOS.nox.unit.install.v1"), "unit");
        assertEq(w[4], _n(100 ether), "price");
        assertEq(w[5], _a(payout), "payout");
        assertEq(w[10], _n(1), "active");
        assertEq(w[11], _n(1), "stakeLocked");
        assertEq(w[12], _n(0), "open");
        vm.prank(buyer);
        work.buy(id, 100 ether);
        w = _words(abi.encode(work.orderOf(Ids.order(address(work), buyer, id, 0))));
        assertEq(w.length, 5, "orderOf: five words");
        assertEq(w[0], id);
        assertEq(w[1], _a(buyer));
        assertEq(w[3], _n(3), "state Paid is 3");
        assertEq(w[4], _n(100 ether));
    }

    function test_machineOfIsTheWordsTheWalletReads() public {
        Rig memory g = registered(MIN_BOND);
        bytes32[] memory w = _words(abi.encode(bond.machineOf(g.machineId)));
        assertEq(w.length, 12, "machineOf: twelve words");
        assertEq(w[0], _a(g.operator), "operator");
        assertEq(w[3], _n(1), "status Active is 1");
        assertEq(w[5], _a(g.owner), "owner");
        assertEq(w[9], _n(MIN_BOND), "bond");
    }
}
