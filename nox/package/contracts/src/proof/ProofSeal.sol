// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../interfaces/INoxJury.sol";
import {ProofState} from "./ProofState.sol";

/// @notice Hidden tests sealed to the drawn jurors. Each machine's operator
/// publishes an X25519 key. Once a panel is drawn, the poster wraps the
/// vault key to each juror's key and posts the five wraps before the
/// panel's commit window closes; only those jurors can open the tests, and
/// the key is never published on chain. An appeal panel is sealed the same
/// way. The contract cannot read a wrap; a juror that cannot open its own
/// votes bit SEAL_FAILED_BIT, and a majority for it is the poster's default.
abstract contract ProofSeal is ProofState {
    function setSealKey(bytes32 machineId, bytes32 key) external {
        if (bond.operatorOf(machineId) != msg.sender) revert NotOperator();
        sealKey[machineId] = key;
        emit SealKeySet(machineId, key);
    }

    /// @dev A juror with no key gets an empty wrap; any other wrap is
    /// exactly WRAP_LEN bytes.
    function seal(bytes32 bountyId, bytes32 panelId, bytes[5] calldata wrapped) external {
        Bounty storage b = bounties[bountyId];
        if (!b.sealedTests) revert NotSealedTests();
        if (msg.sender != b.poster) revert NotPoster();
        if (b.state != State.Judging) revert WrongState(b.state);
        if (panelId != b.juryId && jury.appealOf(panelId) != b.juryId) revert NotItsPanel(panelId);
        if (sealOf[panelId] != bytes32(0)) revert AlreadySealed(panelId);
        INoxJury.Panel memory p = jury.panelOf(panelId);
        if (p.state != INoxJury.PanelState.Drawn) revert NotItsPanel(panelId);
        if (block.timestamp >= p.commitEnd) revert TooLate();
        bytes32[5] memory keys;
        for (uint8 i; i < 5; ++i) {
            keys[i] = sealKey[p.jurors[i]];
            uint256 want = keys[i] == bytes32(0) ? 0 : WRAP_LEN;
            if (wrapped[i].length != want) revert BadWrap(i);
        }
        sealOf[panelId] = keccak256(abi.encode(wrapped));
        emit Sealed(bountyId, panelId, p.jurors, keys, wrapped);
    }
}
