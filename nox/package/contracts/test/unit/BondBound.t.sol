// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {Blake3} from "../../src/lib/Blake3.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {BondFixture} from "../helpers/BondFixture.sol";
import {QuoteBuilder} from "../helpers/QuoteBuilder.sol";

/// @notice Registration from the quote a NØNOS kernel signs: extraData is
/// binding.rs's BLAKE3 fold of the nonce with the registry root and DMA
/// posture, so a quote for any other root or posture is refused.
contract BondBoundTest is BondFixture {
    function _posture() private pure returns (INoxMachineBondTypes.Posture memory) {
        return INoxMachineBondTypes.Posture(keccak256("capsule registry root"), 1, true, 0, 3);
    }

    function _bound(bytes32 nonce, INoxMachineBondTypes.Posture memory p)
        private
        pure
        returns (bytes32)
    {
        return Blake3.hash(
            abi.encodePacked(
                "nonos.attest.bind.v3",
                nonce,
                p.registryRoot,
                p.dmaVendor,
                p.dmaEnforcing,
                p.unconfinedGrants,
                p.identityDevices
            )
        );
    }

    function _kernelQuote(Rig memory g, INoxMachineBondTypes.Posture memory p)
        private
        view
        returns (bytes memory q, bytes32 r, bytes32 s)
    {
        uint64 refBlock = uint64(block.number - 1);
        bytes32 nonce =
            Ids.quoteNonce(address(bond), g.machineId, g.operator, refBlock, blockhash(refBlock));
        q = QuoteBuilder.standard(_bound(nonce, p), DIGEST);
        (r, s) = vm.signP256(g.akKey, sha256(q));
    }

    function _attempt(
        Rig memory g,
        INoxMachineBondTypes.Posture memory shown,
        bytes memory q,
        bytes32 r,
        bytes32 s
    ) private {
        mint(g.owner, MIN_BOND);
        INoxMachineBondTypes.Registration memory reg = registration(g);
        vm.startPrank(g.owner);
        nox.approve(address(bond), MIN_BOND);
        bond.registerBound(reg, shown, q, r, s, new bytes32[](0), MIN_BOND);
        vm.stopPrank();
    }

    function test_registersFromTheKernelsBoundQuote() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = _kernelQuote(g, _posture());
        mint(g.owner, MIN_BOND);
        INoxMachineBondTypes.Registration memory reg = registration(g);
        vm.startPrank(g.owner);
        nox.approve(address(bond), MIN_BOND);
        vm.expectEmit(address(bond));
        emit INoxMachineBondTypes.PostureAttested(
            g.machineId, 0, keccak256("capsule registry root"), 1, true, 0, 3
        );
        bond.registerBound(reg, _posture(), q, r, s, new bytes32[](0), MIN_BOND);
        vm.stopPrank();
        assertTrue(bond.isActive(g.machineId));
    }

    function test_refusesAPostureOtherThanTheOneQuoted() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = _kernelQuote(g, _posture());
        INoxMachineBondTypes.Posture memory claimed = _posture();
        claimed.unconfinedGrants = 0;
        claimed.dmaEnforcing = false;
        vm.expectRevert(INoxMachineBondTypes.QuoteMismatch.selector);
        this.attempt(g, claimed, q, r, s);
        claimed = _posture();
        claimed.registryRoot = keccak256("a cleaner list of capsules");
        vm.expectRevert(INoxMachineBondTypes.QuoteMismatch.selector);
        this.attempt(g, claimed, q, r, s);
    }

    function test_aRawNonceQuoteIsNotABoundOne() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        vm.expectRevert(INoxMachineBondTypes.QuoteMismatch.selector);
        this.attempt(g, _posture(), q, r, s);
    }

    function test_reattestsBound() public {
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = _kernelQuote(g, _posture());
        _attempt(g, _posture(), q, r, s);
        vm.roll(block.number + 10);
        (q, r, s) = _kernelQuote(g, _posture());
        vm.expectEmit(address(bond));
        emit INoxMachineBondTypes.Reattested(g.machineId, 1, release);
        vm.expectEmit(address(bond));
        emit INoxMachineBondTypes.PostureAttested(
            g.machineId, 1, keccak256("capsule registry root"), 1, true, 0, 3
        );
        vm.prank(g.operator);
        bond.reattestBound(g.machineId, release, uint64(block.number - 1), _posture(), q, r, s);
        assertEq(bond.machineOf(g.machineId).attestations, 2);
    }

    function attempt(
        Rig memory g,
        INoxMachineBondTypes.Posture memory p,
        bytes memory q,
        bytes32 r,
        bytes32 s
    ) external {
        _attempt(g, p, q, r, s);
    }
}
