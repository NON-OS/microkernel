// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";
import {MarketFeedEvents} from "../helpers/MarketFeedEvents.sol";

/// @notice The market feed's fixture (abi/market_feed.md): one market run
/// through every one of the feed's eighteen events, its logs written as the
/// contracts emitted them to userland/settle_proto/tests/fixtures/
/// market_logs.txt, which settle_proto's market test decodes and re-encodes
/// byte for byte. FeeTaken and Slashed are written in the layout of the
/// Vyper set (nox/vyper/src), which the OS reads: FeeTaken's epoch is a
/// uint256, and Slashed's reason is a data word, not a topic. With
/// WRITE_FIXTURES=1 this writes the file; otherwise it fails if the
/// committed file is not what the contracts emit now.
contract MarketFeedFixtureTest is WorkFixture, MarketFeedEvents {
    uint256 internal constant ABSENT = type(uint256).max;
    string internal constant PATH = "../../../userland/settle_proto/tests/fixtures/market_logs.txt";
    address internal buyer = makeAddr("buyer");
    address internal poster = makeAddr("poster");

    function _contest(Rig memory seller, uint256 n) private returns (bytes32 juryId) {
        uint256 price = n * 1 ether;
        bytes32 id = listed(seller, listing(1, 3, price, makeAddr("payout"), bytes32(0)));
        vm.startPrank(buyer);
        bytes32 orderId = work.buyEscrowed(id, price);
        work.contest(orderId);
        vm.stopPrank();
        juryId = Ids.jury(address(jury), 2, orderId, 0);
    }

    function _market() private {
        grow(14);
        funded(buyer, 10_000 ether);
        funded(poster, 10_000 ether);
        (Rig memory honest, Rig memory liar) = (city[12], city[13]);
        mint(address(this), 0.5 ether);
        nox.approve(address(bond), 0.5 ether);
        bond.topUpBond(honest.machineId, 0.5 ether);
        bytes32 id = listed(honest, listing(1, 1, 20 ether, makeAddr("payout"), bytes32(0)));
        vm.prank(buyer);
        work.buy(id, 20 ether);
        judge(_contest(honest, 1), [uint256(1), 1, 1, 0, 0]);
        judge(_contest(liar, 2), all(0));
        bytes32 failing = _contest(honest, 3);
        judge(failing, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        judge(failing, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        vm.prank(honest.operator);
        work.delist(id);
        _bounties();
        vm.prank(city[11].owner);
        bond.requestExit(city[11].machineId);
    }

    function _bounties() private {
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        uint64 t0 = uint64(vm.getBlockTimestamp());
        vm.startPrank(poster);
        nox.approve(address(proofs), type(uint256).max);
        bytes32 lapsing = work.post(keccak256("vault"), 5 ether, t0 + 7 days, t0 + 9 days);
        bytes32 unmet = proofs.post(keccak256("unmet"), 7 ether, t0 + 3 days, t0 + 5 days);
        bytes32 won = proofs.post(keccak256("won"), 9 ether, t0 + 3 days, t0 + 5 days);
        vm.stopPrank();
        bytes32 c = Ids.proofCommit(won, city[0].machineId, keccak256("proof"), bytes32(0));
        vm.prank(city[0].operator);
        proofs.commit(won, city[0].machineId, c);
        vm.warp(t0 + 3 days);
        vm.prank(city[0].operator);
        proofs.reveal(won, city[0].machineId, keccak256("proof"), bytes32(0));
        vm.warp(t0 + 9 days);
        work.lapseBounty(lapsing);
        proofs.judge(unmet);
        judge(proofs.judge(won), all(1));
    }

    function test_theFeedsFixtureIsWhatTheContractsEmit() public {
        vm.recordLogs();
        _market();
        Vm.Log[] memory logs = vm.getRecordedLogs();
        string memory out;
        uint256 seen;
        for (uint256 i; i < logs.length; ++i) {
            (string memory from, uint256 bit) = _feeds(logs[i]);
            if (bit == 0) continue;
            seen |= bit;
            (bytes32[] memory topics, bytes memory data) = _vyper(logs[i]);
            out = string.concat(out, from, " ", _topics(topics), " ", vm.toString(data), "\n");
        }
        assertEq(seen, (1 << 18) - 1, "every one of the feed's eighteen events");
        if (vm.envOr("WRITE_FIXTURES", false)) {
            vm.writeFile(PATH, out);
        } else {
            assertEq(vm.readFile(PATH), out, "the fixture is stale: WRITE_FIXTURES=1 forge test");
        }
    }

    /// @dev `l` as the Vyper set logs it: FeeTaken (feed event 5) under the
    /// topic0 of FeeTaken(bytes32,uint256,uint256), and Slashed (feed event
    /// 12) with its reason moved from the second topic to the first data word.
    function _vyper(Vm.Log memory l) private view returns (bytes32[] memory t, bytes memory d) {
        if (l.topics[0] == FEED[5]) {
            t = new bytes32[](2);
            (t[0], t[1]) = (keccak256("FeeTaken(bytes32,uint256,uint256)"), l.topics[1]);
            return (t, l.data);
        }
        if (l.topics[0] == FEED[12]) {
            t = new bytes32[](3);
            (t[0], t[1], t[2]) = (l.topics[0], l.topics[1], l.topics[3]);
            return (t, abi.encodePacked(l.topics[2], l.data));
        }
        return (l.topics, l.data);
    }

    function _topics(bytes32[] memory t) private pure returns (string memory s) {
        for (uint256 i; i < t.length; ++i) {
            s = string.concat(s, i == 0 ? "" : ",", vm.toString(t[i]));
        }
    }

    /// @dev Whose log this is and the feed's bit for its event, or 0.
    function _feeds(Vm.Log memory l) private view returns (string memory, uint256) {
        if (l.emitter == address(work)) return ("settlement", bitIn(l.topics[0], 0, 6));
        if (l.emitter == address(jury)) return ("jury", bitIn(l.topics[0], 6, 11));
        if (l.emitter == address(bond)) return ("bond", bitIn(l.topics[0], 11, 15));
        if (l.emitter == address(proofs)) return ("proof", bitIn(l.topics[0], 15, 18));
        return ("", 0);
    }
}
