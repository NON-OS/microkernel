// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {TimelockController} from "@openzeppelin/contracts/governance/TimelockController.sol";
import {Deploy} from "../../script/Deploy.s.sol";
import {DeployChecks} from "../../script/deploy/DeployChecks.sol";
import {DeployConfig} from "../../script/deploy/DeployConfig.sol";
import {MockNox} from "../helpers/MockNox.sol";

/// @notice A test token that says it is V3_1, as the live one does.
contract VersionedNox is MockNox {
    function noxVersion() external pure returns (string memory) {
        return "NONOS_NOX_MAINNET_V3_1";
    }
}

/// @notice Any contract stands in for the Safe: the checks ask only that it
/// has code and holds the timelock's roles.
contract SafeStandIn {}

/// @notice The deploy script's refusals without a fork, so every check.sh
/// run holds them (ForkDeploy holds the same against the live NOX and Safe).
contract DeployChecksTest is Test {
    address internal deployer = makeAddr("throwaway deployer");
    Deploy internal script;
    DeployConfig.Config internal c;

    function setUp() public {
        script = new Deploy();
        address safe = address(new SafeStandIn());
        c = DeployConfig.Config({
            chainId: block.chainid,
            nox: address(new VersionedNox()),
            safe: safe,
            timelock: _timelock(7 days, safe),
            guardian: makeAddr("guardian"),
            treasury: makeAddr("treasury"),
            minBond: 1_000 ether,
            bondCap: 100_000 ether,
            settleCap: 100_000 ether,
            feeBps: 500,
            juryFee: 50 ether,
            anchorStake: 100 ether
        });
    }

    function _timelock(uint256 delay, address proposer) private returns (address) {
        address[] memory who = new address[](1);
        who[0] = proposer;
        return address(new TimelockController(delay, who, who, address(0)));
    }

    function _refused(bytes memory why) private {
        vm.expectRevert(why);
        script.deploy(c, deployer);
    }

    function test_aFullRunPairsTheFive() public {
        script.deploy(c, deployer);
        assertEq(vm.getNonce(deployer), 5);
    }

    function test_refusals() public {
        c.chainId = block.chainid + 1;
        _refused(abi.encodeWithSelector(DeployChecks.WrongChain.selector, c.chainId, block.chainid));
        c.chainId = block.chainid;
        address plain = address(new MockNox());
        address nox = c.nox;
        c.nox = plain;
        _refused(abi.encodeWithSelector(DeployChecks.NotNox.selector, plain));
        c.nox = nox;
        address fast = _timelock(7 days - 1, c.safe);
        address good = c.timelock;
        c.timelock = fast;
        _refused(abi.encodeWithSelector(DeployChecks.TimelockTooFast.selector, 7 days - 1));
        c.timelock = _timelock(7 days, makeAddr("someone else"));
        _refused(abi.encodeWithSelector(DeployChecks.SafeCannotDrive.selector, c.timelock, c.safe));
        c.timelock = good;
        c.guardian = c.timelock;
        _refused(abi.encodeWithSelector(DeployChecks.RolesOverlap.selector));
        c.guardian = makeAddr("guardian");
        c.feeBps = 1001;
        _refused(abi.encodeWithSelector(DeployChecks.FeeTooHigh.selector, 1001));
        c.feeBps = 500;
        c.anchorStake = 0;
        _refused(abi.encodeWithSelector(DeployChecks.ZeroValue.selector, "anchorStake"));
    }
}
