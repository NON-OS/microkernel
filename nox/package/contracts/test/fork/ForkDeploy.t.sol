// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {TimelockController} from "@openzeppelin/contracts/governance/TimelockController.sol";
import {Deploy} from "../../script/Deploy.s.sol";
import {DeployChecks} from "../../script/deploy/DeployChecks.sol";
import {DeployConfig} from "../../script/deploy/DeployConfig.sol";
import {DeployVerify} from "../../script/deploy/DeployVerify.sol";

/// @notice The owner's deployment rehearsed on a local fork of mainnet with
/// the live NOX and the project Safe, from a throwaway local account: every
/// refusal the script makes before sending anything, and a full run.
contract ForkDeployTest is Test {
    address internal constant NOX = 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA;
    address internal constant SAFE = 0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc;
    address internal constant USDC = 0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48;
    address internal deployer = makeAddr("throwaway deployer");
    Deploy internal script;
    DeployConfig.Config internal c;

    function setUp() public {
        vm.createSelectFork(vm.rpcUrl("mainnet"), 26_550_773);
        script = new Deploy();
        c = DeployConfig.Config({
            chainId: 1,
            nox: NOX,
            safe: SAFE,
            timelock: _timelock(7 days, SAFE),
            guardian: makeAddr("guardian safe"),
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

    function test_theOwnersDeploymentPairsAllFiveAndHoldsTheConfig() public {
        DeployVerify.Deployed memory d = script.deploy(c, deployer);
        assertEq(d.bond.timelock(), c.timelock);
        assertEq(address(d.jury.bond()), address(d.bond));
        assertEq(vm.getNonce(deployer), 5);
    }

    function test_refusesAnotherChain() public {
        c.chainId = 31_337;
        _refused(abi.encodeWithSelector(DeployChecks.WrongChain.selector, 31_337, 1));
    }

    function test_refusesATokenThatIsNotNox() public {
        c.nox = USDC;
        _refused(abi.encodeWithSelector(DeployChecks.NotNox.selector, USDC));
    }

    function test_refusesATimelockThatDelaysLessThanSevenDays() public {
        c.timelock = _timelock(7 days - 1, SAFE);
        _refused(abi.encodeWithSelector(DeployChecks.TimelockTooFast.selector, 7 days - 1));
    }

    function test_refusesATimelockAnAccountCanCallAtOnce() public {
        c.timelock = makeAddr("an account, not a timelock");
        _refused(abi.encodeWithSelector(DeployChecks.NotAContract.selector, c.timelock));
    }

    function test_refusesATimelockTheSafeDoesNotDrive() public {
        c.timelock = _timelock(7 days, makeAddr("someone else"));
        _refused(abi.encodeWithSelector(DeployChecks.SafeCannotDrive.selector, c.timelock, SAFE));
    }

    function test_refusesATimelockTheDeployerCanStillDrive() public {
        address[] memory who = new address[](2);
        (who[0], who[1]) = (SAFE, deployer);
        c.timelock = address(new TimelockController(7 days, who, who, address(0)));
        _refused(
            abi.encodeWithSelector(DeployChecks.DeployerKeepsARole.selector, c.timelock, deployer)
        );
    }

    function test_refusesAGuardianThatIsTheTimelock() public {
        c.guardian = c.timelock;
        _refused(abi.encodeWithSelector(DeployChecks.RolesOverlap.selector));
    }

    function test_refusesAFeeAboveTenPercent() public {
        c.feeBps = 1001;
        _refused(abi.encodeWithSelector(DeployChecks.FeeTooHigh.selector, 1001));
    }

    function test_refusesAZeroMinimumBond() public {
        c.minBond = 0;
        _refused(abi.encodeWithSelector(DeployChecks.ZeroValue.selector, "minBond"));
    }
}
