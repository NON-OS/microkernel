// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";
import {ReentrantNox, Reenterer} from "../helpers/ReentrantNox.sol";

/// @notice The three books this test reads, shared by the jury, the
/// registry and the proof bounty.
interface ICreditBook {
    function credit(address who) external view returns (uint256);
    function held() external view returns (uint256);
    function totalCredit() external view returns (uint256);
}

/// @notice THREAT-MODEL X11 for the other three contracts that hold credit:
/// the jury (an appeal deposit refunded), the release registry (a challenge
/// stake refunded) and the proof bounty (a lapsed bounty refunded). Under a
/// token that calls the recipient back mid-transfer, a second withdrawal
/// inside the first pays nothing, and each contract still holds exactly
/// what it owes.
contract AttackReentryClientsTest is WorkFixture {
    bytes32 internal constant BAD = keccak256("a backdoored build");
    Reenterer internal thief;

    function token() internal override returns (IERC20) {
        return new ReentrantNox();
    }

    function setUp() public override {
        super.setUp();
        thief = new Reenterer();
        mint(address(thief), 10_000 ether);
    }

    /// @dev Withdraws the thief's credit from `target` with the token's
    /// hook armed, and checks it was paid exactly once. The target is first
    /// sent `owed` more NOX than it accounts for, so a second payment would
    /// not fail for want of funds: only the contract can refuse it.
    function _withdrawOnce(address target, uint256 owed) private {
        mint(target, owed);
        uint256 before = nox.balanceOf(address(thief));
        bytes memory call = abi.encodeWithSignature("withdrawCredit(address)", address(thief));
        thief.aim(target, call);
        ReentrantNox(address(nox)).hook(address(thief));
        vm.prank(address(thief));
        (bool ok,) = target.call(call);
        assertTrue(ok, "the first withdrawal pays");
        assertTrue(thief.tried(), "the token handed over control");
        assertFalse(thief.succeeded(), "the second withdrawal is refused");
        assertEq(nox.balanceOf(address(thief)) - before, owed, "paid exactly once");
        ICreditBook book = ICreditBook(target);
        assertEq(book.credit(address(thief)), 0);
        assertEq(nox.balanceOf(target), book.held() + book.totalCredit() + owed, "books");
    }

    function test_attack_anAppellantReenteringTheJuryIsPaidOnce() public {
        Rig memory seller = registered(MIN_BOND);
        grow(12);
        address buyer = funded(makeAddr("buyer"), 10_000 ether);
        bytes32 id = listed(seller, listing(1, 3, 200 ether, makeAddr("payout"), bytes32(0)));
        vm.startPrank(buyer);
        bytes32 orderId = work.buyEscrowed(id, 200 ether);
        work.contest(orderId);
        vm.stopPrank();
        bytes32 juryId = Ids.jury(address(jury), 2, orderId, 0);
        decide(juryId, [uint256(1), 1, 1, 0, 0]);
        vm.startPrank(address(thief));
        nox.approve(address(jury), type(uint256).max);
        bytes32 appealId = jury.appeal(juryId);
        vm.stopPrank();
        decide(appealId, all(0));
        uint256 owed = jury.credit(address(thief));
        assertGt(owed, 0);
        _withdrawOnce(address(jury), owed);
    }

    function test_attack_aChallengerReenteringTheRegistryIsPaidOnce() public {
        grow(14);
        vm.prank(makeAddr("publisher"));
        bytes32 anchorId =
            registry.publish(keccak256("source tree"), keccak256("recipe"), keccak256("good"));
        for (uint256 i; i < 3; ++i) {
            vm.prank(city[i].operator);
            registry.attest(anchorId, city[i].machineId, BAD);
        }
        vm.startPrank(address(thief));
        nox.approve(address(registry), type(uint256).max);
        bytes32 juryId = registry.challenge(anchorId, BAD);
        vm.stopPrank();
        judge(juryId, all(0));
        uint256 owed = registry.credit(address(thief));
        assertEq(owed, ANCHOR_STAKE);
        _withdrawOnce(address(registry), owed);
    }

    function test_attack_aPosterReenteringTheProofBountyIsPaidOnce() public {
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        uint64 t0 = uint64(vm.getBlockTimestamp());
        vm.startPrank(address(thief));
        nox.approve(address(proofs), type(uint256).max);
        bytes32 bountyId =
            proofs.post(keccak256("a statement"), 400 ether, t0 + 3 days, t0 + 5 days);
        vm.stopPrank();
        vm.warp(t0 + 5 days);
        proofs.judge(bountyId);
        uint256 owed = proofs.credit(address(thief));
        assertEq(owed, 400 ether + JURY_FEE);
        _withdrawOnce(address(proofs), owed);
    }
}
