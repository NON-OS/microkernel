// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The two settlement logs the OS decodes, in the exact shape its
/// decoders accept (userland/settle_proto: opened_log.rs Opened::from_log
/// and purchased.rs Purchased::from_log). Each refuses a log with a topic
/// or a data word more or fewer than it expects, so the indexing of every
/// field is pinned here: ChannelOpened has three topics after its
/// signature (channelId, payer, payee) and five data words; Purchased has
/// three topics (orderId, listingId, buyer) and two data words. The
/// signatures are the strings settle_proto hashes (CHANNEL_OPENED,
/// PURCHASED), whose topics its own tests pin.
contract LogParityTest is WorkFixture {
    string internal constant CHANNEL_OPENED =
        "ChannelOpened(bytes32,address,address,bytes32,uint256,uint64,uint64,address)";
    string internal constant PURCHASED = "Purchased(bytes32,bytes32,address,uint256,bool)";

    function _word(address a) private pure returns (bytes32) {
        return bytes32(uint256(uint160(a)));
    }

    /// @dev The one log the settlement left with this signature.
    function _one(Vm.Log[] memory logs, string memory sig) private view returns (Vm.Log memory l) {
        uint256 n;
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter != address(work)) continue;
            if (logs[i].topics[0] == keccak256(bytes(sig))) (l, n) = (logs[i], n + 1);
        }
        assertEq(n, 1, sig);
    }

    function test_theChannelOpenedLogIsTheShapeTheOsReads() public {
        assertEq(IWorkEvents.ChannelOpened.selector, keccak256(bytes(CHANNEL_OPENED)));
        address payer = funded(makeAddr("meter"), 100 ether);
        (address payee, address reclaim) = (makeAddr("host"), makeAddr("reclaim"));
        bytes32 listingId = keccak256("a session listing");
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        uint64 expiry = uint64(vm.getBlockTimestamp() + 30 days);
        vm.recordLogs();
        vm.prank(payer);
        work.open(payee, listingId, 100 ether, expiry, reclaim);
        Vm.Log memory l = _one(vm.getRecordedLogs(), CHANNEL_OPENED);
        assertEq(l.topics.length, 4, "the signature and three indexed fields");
        assertEq(l.topics[1], Ids.channel(address(work), payer, payee, listingId, 0));
        assertEq(l.topics[2], _word(payer));
        assertEq(l.topics[3], _word(payee));
        assertEq(l.data.length, 5 * 32, "five data words");
        assertEq(l.data, abi.encode(listingId, uint256(100 ether), expiry, uint64(0), reclaim));
    }

    function test_thePurchasedLogIsTheShapeTheOsReads() public {
        assertEq(IWorkEvents.Purchased.selector, keccak256(bytes(PURCHASED)));
        Rig memory seller = registered(MIN_BOND);
        address buyer = funded(makeAddr("buyer"), 100 ether);
        bytes32 id = listed(seller, listing(1, 1, 100 ether, makeAddr("payout"), bytes32(0)));
        vm.recordLogs();
        vm.prank(buyer);
        work.buy(id, 100 ether);
        Vm.Log memory l = _one(vm.getRecordedLogs(), PURCHASED);
        assertEq(l.topics.length, 4, "the signature and three indexed fields");
        assertEq(l.topics[1], Ids.order(address(work), buyer, id, 0));
        assertEq(l.topics[2], id);
        assertEq(l.topics[3], _word(buyer));
        assertEq(l.data, abi.encode(uint256(100 ether), false), "two data words");
    }
}
