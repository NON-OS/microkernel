// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {BondState} from "./BondState.sol";
import {Ids} from "../lib/Ids.sol";

/// @notice What governance may change on the bond: published releases,
/// accepted enrolment roots, the minimum bond and the cap. None of it moves
/// a balance (GOVERNANCE.md).
abstract contract BondAdmin is BondState {
    function publishRelease(bytes32 pcrSelectHash, bytes32 pcrDigest, bytes32 sourceHash)
        external
        onlyTimelock
        returns (bytes32 release)
    {
        release = Ids.image(pcrSelectHash, pcrDigest);
        releases[release] = Release({published: true, revoked: false});
        emit ReleasePublished(release, sourceHash);
    }

    /// @dev The guardian may revoke for a security response: it stops new
    /// work under the release and moves nothing.
    function revokeRelease(bytes32 release) external onlyGuard {
        if (!releases[release].published) revert ReleaseNotLive(release);
        releases[release].revoked = true;
        emit ReleaseRevoked(release);
    }

    function setEnrolRoot(bytes32 root, bool accepted) external onlyTimelock {
        enrolRoots[root] = accepted;
        emit EnrolRootSet(root, accepted);
    }

    function setMinBond(uint256 minBond_) external onlyTimelock {
        if (minBond_ == 0) revert BondTooSmall(0, 1);
        minBond = minBond_;
        emit MinBondSet(minBond_);
    }

    function setCap(uint256 cap_) external onlyTimelock {
        cap = cap_;
        emit CapSet(cap_);
    }
}
