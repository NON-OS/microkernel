// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {DeployConfig} from "../../script/deploy/DeployConfig.sol";
import {DeployVerify} from "../../script/deploy/DeployVerify.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The deploy script's after-checks against a real deployment of
/// the five (the fixture's): they pass on the configuration it was built
/// with, and name the field when any one configured value differs.
contract DeployVerifyTest is WorkFixture {
    function _deployed() private view returns (DeployVerify.Deployed memory) {
        return DeployVerify.Deployed(bond, work, jury, registry, proofs);
    }

    function _config() private view returns (DeployConfig.Config memory) {
        return DeployConfig.Config({
            chainId: block.chainid,
            nox: address(nox),
            safe: address(0),
            timelock: timelock,
            guardian: guardian,
            treasury: treasury,
            minBond: MIN_BOND,
            bondCap: CAP,
            settleCap: CAP,
            feeBps: FEE_BPS,
            juryFee: JURY_FEE,
            anchorStake: ANCHOR_STAKE
        });
    }

    /// @dev External, so a refusal can be expected.
    function verify(DeployConfig.Config memory c) external view {
        DeployVerify.check(_deployed(), c);
    }

    function _refused(DeployConfig.Config memory c, string memory what) private {
        vm.expectRevert(abi.encodeWithSelector(DeployVerify.Mismatch.selector, what));
        this.verify(c);
    }

    function test_theFixturesDeploymentPassesItsOwnConfig() public view {
        this.verify(_config());
    }

    function test_eachDifferentValueIsNamed() public {
        DeployConfig.Config memory c = _config();
        c.timelock = makeAddr("another timelock");
        _refused(c, "timelock");
        c = _config();
        c.guardian = makeAddr("another guardian");
        _refused(c, "guardian");
        c = _config();
        c.nox = makeAddr("another token");
        _refused(c, "token");
        c = _config();
        c.minBond = MIN_BOND + 1;
        _refused(c, "bond parameters");
        c = _config();
        c.feeBps = FEE_BPS + 1;
        _refused(c, "settlement fee or cap");
        c = _config();
        c.juryFee = JURY_FEE + 1;
        _refused(c, "jury fees");
        c = _config();
        c.anchorStake = ANCHOR_STAKE + 1;
        _refused(c, "anchor stake");
    }

    function test_aPausedContractIsRefusedAtBirth() public {
        vm.prank(guardian);
        proofs.pause();
        _refused(_config(), "paused at birth");
    }
}
