// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";
import {RegistryState} from "./RegistryState.sol";

/// @notice Challenging a claimed digest. The challenger pays the jury fee
/// and a stake; a jury of five bonded machines, none of them an attester of
/// the digest, rebuilds the release. If the digest reproduces, the stake
/// goes to its attesters; if not, the stake comes back and every attester
/// is slashed, half its bond to the challenger. The jurors who voted with
/// the outcome share the fee. A jury that fails refunds both.
abstract contract RegistryChallenges is RegistryState {
    function challenge(bytes32 anchorId, bytes32 digest)
        external
        whenNotPaused
        nonReentrant
        returns (bytes32 juryId)
    {
        require(bond.juryReady(), "too few machines");
        bytes32 claimId = Ids.claim(anchorId, digest);
        Claim storage c = claims[claimId];
        if (c.state != ClaimState.Open) revert WrongClaimState(c.state);
        if (c.attesters.length == 0) revert NoAttesters();
        uint256 n = challenges[claimId];
        if (n >= 2 ** 32) revert TooManyChallenges();
        challenges[claimId] = n + 1;
        (uint256 fee, uint256 s) = (juryFee, stake);
        // Every write the jury id does not decide comes before the call to
        // the jury (checks, effects, interactions).
        (c.state, c.challenger, c.fee, c.stake) = (ClaimState.Challenged, msg.sender, fee, s);
        held += fee + s;
        juryId = jury.open(SUBJECT_RELEASE, keccak256(abi.encode(claimId, n)), c.attesters);
        c.juryId = juryId;
        claimOfJury[juryId] = claimId;
        if (fee + s != 0) NoxFlow.pull(nox, msg.sender, fee + s);
        emit Challenged(claimId, msg.sender, juryId);
    }

    function onVerdict(bytes32 juryId, uint256 outcome, bool failed, address[] calldata winners)
        external
        nonReentrant
    {
        if (msg.sender != address(jury)) revert NotJury();
        bytes32 claimId = claimOfJury[juryId];
        if (claimId == bytes32(0)) revert UnknownJury(juryId);
        delete claimOfJury[juryId];
        Claim storage c = claims[claimId];
        address challenger = c.challenger;
        if (failed) {
            c.state = ClaimState.Open;
            held -= c.fee + c.stake;
            _credit(challenger, c.fee + c.stake);
            emit ChallengeFailed(claimId);
            return;
        }
        _split(c.fee, winners);
        if (outcome & REPRODUCES != 0) {
            c.state = ClaimState.Upheld;
            _split(c.stake, _owners(c.attesters));
            emit Upheld(claimId);
            return;
        }
        c.state = ClaimState.Refuted;
        held -= c.stake;
        _credit(challenger, c.stake);
        emit Refuted(claimId);
        for (uint256 i; i < c.attesters.length; ++i) {
            _slash(claimId, c.attesters[i], challenger);
        }
    }

    /// @dev A machine already slashed, or gone, is named rather than
    /// allowed to stop the verdict.
    function _slash(bytes32 claimId, bytes32 machineId, address prover) private {
        try bond.slashFor(machineId, prover) returns (uint256 amount) {
            emit AttesterSlashed(claimId, machineId, amount);
        } catch {
            emit AttesterGone(claimId, machineId);
        }
    }

    function _owners(bytes32[] storage machines) private view returns (address[] memory out) {
        out = new address[](machines.length);
        for (uint256 i; i < machines.length; ++i) {
            out[i] = bond.ownerOf(machines[i]);
        }
    }
}
