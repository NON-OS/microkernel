// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Script, console2} from "forge-std/Script.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {NoxJury} from "../src/NoxJury.sol";
import {NoxMachineBond} from "../src/NoxMachineBond.sol";
import {NoxProofBounty} from "../src/NoxProofBounty.sol";
import {NoxReleaseRegistry} from "../src/NoxReleaseRegistry.sol";
import {NoxWorkSettlement} from "../src/NoxWorkSettlement.sol";
import {DeployChecks} from "./deploy/DeployChecks.sol";
import {DeployConfig} from "./deploy/DeployConfig.sol";
import {DeployVerify} from "./deploy/DeployVerify.sol";

/// @notice The owner's deployment (spec/DEPLOY.md). It checks the chain,
/// the token, the timelock and the parameters before sending anything,
/// deploys the five contracts from five consecutive nonces of the sender in
/// the one order their immutables allow, checks every pairing after, and
/// prints the addresses the token Safe must make fee exempt. Run it first
/// without --broadcast: a simulation sends nothing.
contract Deploy is Script {
    function run() external returns (DeployVerify.Deployed memory d) {
        DeployConfig.Config memory c = DeployConfig.fromEnv(vm);
        d = deploy(c, msg.sender);
        console2.log("bond", address(d.bond));
        console2.log("settlement", address(d.work));
        console2.log("jury", address(d.jury));
        console2.log("release registry", address(d.registry));
        console2.log("proof bounty", address(d.proofs));
        console2.log("the token Safe must call setExemptions(addr, true, true) on all five");
    }

    function deploy(DeployConfig.Config memory c, address deployer)
        public
        returns (DeployVerify.Deployed memory d)
    {
        DeployChecks.before(c, deployer);
        uint64 n = vm.getNonce(deployer);
        address settlement = vm.computeCreateAddress(deployer, n + 1);
        address jury = vm.computeCreateAddress(deployer, n + 2);
        address[] memory clients = new address[](2);
        clients[0] = vm.computeCreateAddress(deployer, n + 3);
        clients[1] = vm.computeCreateAddress(deployer, n + 4);
        IERC20 nox = IERC20(c.nox);
        vm.startBroadcast(deployer);
        d.bond = new NoxMachineBond(
            nox, c.treasury, settlement, jury, clients, c.timelock, c.guardian, c.minBond, c.bondCap
        );
        d.work = new NoxWorkSettlement(
            nox,
            d.bond,
            NoxJury(jury),
            c.treasury,
            c.timelock,
            c.guardian,
            c.feeBps,
            c.juryFee,
            c.settleCap
        );
        d.jury = new NoxJury(d.bond, address(d.work), clients);
        d.registry = new NoxReleaseRegistry(
            nox, d.bond, d.jury, c.treasury, c.timelock, c.guardian, c.juryFee, c.anchorStake
        );
        d.proofs =
            new NoxProofBounty(nox, d.bond, d.jury, c.treasury, c.timelock, c.guardian, c.juryFee);
        vm.stopBroadcast();
        DeployVerify.check(d, c);
    }
}
