// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity ^0.8.20;

import {VyperBytecode} from "../src/VyperBytecode.sol";

interface IProofAnchor {
    function anchor(bytes32 anchor, uint8 kind, bytes32 scope) external;
    function anchoredAt(bytes32 anchor, uint8 kind, bytes32 scope) external view returns (uint64);
}

interface IAnchorVm {
    function prank(address sender) external;
    function roll(uint256 blockNumber) external;
}

/// @notice halmos check of the compiled NoxProofAnchor bytecode: the first
/// anchoring of a triple is kept.
contract ProofAnchorSymbolic {
    IAnchorVm internal constant VM = IAnchorVm(address(uint160(uint256(keccak256("hevm cheat code")))));
    IProofAnchor internal pa;

    function setUp() public {
        bytes memory code = VyperBytecode.PROOF_ANCHOR;
        address a;
        assembly {
            a := create(0, add(code, 0x20), mload(code))
        }
        require(a != address(0), "deploy failed");
        pa = IProofAnchor(a);
    }

    /// Any caller anchors a triple; any later call by any caller with any
    /// kind, at a later block, leaves the triple's block unchanged.
    function check_first_anchor_kept(address first, address later, bytes32 x, bytes32 scope,
                                     uint8 kind, bytes32 y, bytes32 scope2) public {
        if (x == bytes32(0)) return; // refused: nothing to keep
        VM.roll(1000);
        VM.prank(first);
        pa.anchor(x, 1, scope);
        uint64 at = pa.anchoredAt(x, 1, scope);
        assert(at == uint64(block.number) && at != 0);
        VM.roll(block.number + 1);
        VM.prank(later);
        (bool ok,) = address(pa).call(abi.encodeCall(IProofAnchor.anchor, (y, kind, scope2)));
        ok;
        assert(pa.anchoredAt(x, 1, scope) == at);
    }
}
