// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {IERC5267} from "@openzeppelin/contracts/interfaces/IERC5267.sol";
import {MessageHashUtils} from "@openzeppelin/contracts/utils/cryptography/MessageHashUtils.sol";
import {Statements} from "../../src/lib/Statements.sol";

/// @notice Signs typed data the way the keyring's op 30 does: EIP-712 over
/// the verifying contract's own ERC-5267 domain, hashed independently of the
/// contract's code.
abstract contract StatementSigner {
    Vm private constant VM = Vm(address(uint160(uint256(keccak256("hevm cheat code")))));

    function typedDigest(address verifier, bytes32 structHash) internal view returns (bytes32) {
        (, string memory name, string memory version, uint256 chainId, address verifying,,) =
            IERC5267(verifier).eip712Domain();
        bytes32 domain = keccak256(
            abi.encode(
                keccak256(
                    "EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"
                ),
                keccak256(bytes(name)),
                keccak256(bytes(version)),
                chainId,
                verifying
            )
        );
        return MessageHashUtils.toTypedDataHash(domain, structHash);
    }

    function signDigest(uint256 key, bytes32 digest) internal pure returns (bytes memory) {
        (uint8 v, bytes32 r, bytes32 s) = VM.sign(key, digest);
        return abi.encodePacked(r, s, v);
    }

    function signTyped(uint256 key, address verifier, Statements.Statement memory s)
        internal
        view
        returns (bytes memory)
    {
        bytes32 hash = keccak256(
            abi.encode(
                Statements.TYPEHASH,
                s.machineId,
                s.kind,
                s.subject,
                s.seq,
                s.body,
                s.release,
                s.attestation
            )
        );
        return signDigest(key, typedDigest(verifier, hash));
    }
}
