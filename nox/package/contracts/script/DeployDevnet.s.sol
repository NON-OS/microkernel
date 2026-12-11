// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Script} from "forge-std/Script.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {NoxJury} from "../src/NoxJury.sol";
import {NoxProofBounty} from "../src/NoxProofBounty.sol";
import {NoxReleaseRegistry} from "../src/NoxReleaseRegistry.sol";
import {NoxMachineBond} from "../src/NoxMachineBond.sol";
import {NoxWorkSettlement} from "../src/NoxWorkSettlement.sol";

/// @notice Deploys the three contracts on the local devnet only: a local
/// anvil fork of mainnet run as chain 31337 by tools/devnet.sh. It refuses
/// any other chain, so it cannot deploy to a real network. The sender is the
/// first local account at nonce 0, which puts the contracts where
/// nonos_nox_config's devnet table expects them. The sender stands in for
/// the timelock and the guardian, and receives the treasury share.
contract DeployDevnet is Script {
    IERC20 internal constant NOX = IERC20(0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA);
    uint256 internal constant DEVNET = 31_337;

    error NotDevnet(uint256 chainId);
    error NotFreshDeployer(uint64 nonce);

    function run() external {
        if (block.chainid != DEVNET) revert NotDevnet(block.chainid);
        address me = msg.sender;
        uint64 nonce = vm.getNonce(me);
        if (nonce != 0) revert NotFreshDeployer(nonce);
        address settlement = vm.computeCreateAddress(me, 1);
        address jury = vm.computeCreateAddress(me, 2);
        address[] memory clients = new address[](2);
        clients[0] = vm.computeCreateAddress(me, 3);
        clients[1] = vm.computeCreateAddress(me, 4);
        vm.startBroadcast(me);
        NoxMachineBond bond =
            new NoxMachineBond(NOX, me, settlement, jury, clients, me, me, 1_000 ether, 1e27);
        NoxWorkSettlement work =
            new NoxWorkSettlement(NOX, bond, NoxJury(jury), me, me, me, 500, 50 ether, 1e27);
        NoxJury j = new NoxJury(bond, address(work), clients);
        new NoxReleaseRegistry(NOX, bond, j, me, me, me, 50 ether, 100 ether);
        new NoxProofBounty(NOX, bond, j, me, me, me, 50 ether);
        vm.stopBroadcast();
    }
}
