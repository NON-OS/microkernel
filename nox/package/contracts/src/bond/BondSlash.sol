// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {BondState} from "./BondState.sol";
import {Statements} from "../lib/Statements.sol";

/// @notice Provable lying and its price: the whole bond, half to the prover
/// and half to every other active bond (abi/NOX_WORK_V1.md section 4).
abstract contract BondSlash is BondState, EIP712 {
    function verifyStatement(Statements.Statement calldata s, bytes calldata sig)
        public
        view
        returns (bool)
    {
        address operator = machines[s.machineId].operator;
        if (operator == address(0)) return false;
        bytes32 digest = _hashTypedDataV4(Statements.structHash(s));
        (address signer, ECDSA.RecoverError err,) = ECDSA.tryRecoverCalldata(digest, sig);
        return err == ECDSA.RecoverError.NoError && signer == operator;
    }

    function proveEquivocation(
        Statements.Statement calldata a,
        bytes calldata sigA,
        Statements.Statement calldata b,
        bytes calldata sigB
    ) external nonReentrant {
        if (!verifyStatement(a, sigA) || !verifyStatement(b, sigB)) {
            revert BadSignature();
        }
        if (!Statements.equivocate(a, b)) revert NotLying();
        _slash(a.machineId, SlashReason.Equivocation, msg.sender);
    }

    function proveContradiction(Statements.Statement calldata s, bytes calldata sig)
        external
        nonReentrant
    {
        if (!verifyStatement(s, sig)) revert BadSignature();
        Machine storage m = _machine(s.machineId);
        bool unmade = s.attestation >= m.attestations;
        if (!unmade && attestedRelease[s.machineId][s.attestation] == s.release) revert NotLying();
        _slash(s.machineId, SlashReason.Contradiction, msg.sender);
    }

    /// @dev Called by the settlement, the jury or a client once a jury
    /// majority found a machine's signed result did not reproduce.
    function slashFor(bytes32 machineId, address prover) external nonReentrant returns (uint256) {
        if (!_slasher(msg.sender)) revert NotLocker();
        return _slash(machineId, SlashReason.LostJury, prover);
    }

    function _slash(bytes32 machineId, SlashReason reason, address prover)
        private
        returns (uint256 amount)
    {
        Machine storage m = _machine(machineId);
        if (m.status != Status.Active && m.status != Status.Exiting) {
            revert NothingToSlash(machineId);
        }
        if (prover == address(0)) revert ZeroAddress();
        _touch(machineId);
        _harvest(m);
        if (m.status == Status.Active) _weighOut(machineId, m);
        amount = m.bond;
        m.bond = 0;
        m.locked = 0;
        m.status = Status.Slashed;
        m.rewardDebt = 0;
        _sync(machineId);
        totalBonded -= amount;
        uint256 toProver = amount / 2;
        credit[prover] += toProver;
        _distribute(amount - toProver);
        emit Slashed(machineId, uint8(reason), prover, amount);
        emit BondChanged(machineId, 0, 0);
    }
}
