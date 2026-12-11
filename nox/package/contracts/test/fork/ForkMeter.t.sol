// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {NoxProofBounty} from "../../src/NoxProofBounty.sol";
import {NoxReleaseRegistry} from "../../src/NoxReleaseRegistry.sol";
import {NoxWorkSettlement} from "../../src/NoxWorkSettlement.sol";
import {ForkFixture} from "./ForkFixture.sol";

/// @notice The meter's own calldata, built by nonos_nox_meter and signed by
/// the keyring's signer (userland/nonos_nox_meter/tests/work_devnet.rs),
/// replayed byte for byte against the contracts deployed as the local
/// devnet deploys them: chain 31337, the first local account's first three
/// contracts, on a fork of mainnet carrying the live NOX.
contract ForkMeterTest is ForkFixture {
    address internal constant DEPLOYER = 0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266;
    address internal constant SETTLEMENT_AT = 0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512;
    address internal constant PAYEE = 0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB;

    mapping(string => bytes) internal fixture;

    function clock() internal override {
        super.clock();
        vm.chainId(31_337);
    }

    function deploy() internal override {
        vm.setNonceUnsafe(DEPLOYER, 0);
        settlementAddr = vm.computeCreateAddress(DEPLOYER, 1);
        juryAddr = vm.computeCreateAddress(DEPLOYER, 2);
        address[] memory clients = new address[](2);
        clients[0] = vm.computeCreateAddress(DEPLOYER, 3);
        clients[1] = vm.computeCreateAddress(DEPLOYER, 4);
        vm.startPrank(DEPLOYER);
        bond = new NoxMachineBond(
            nox, treasury, settlementAddr, juryAddr, clients, timelock, guardian, MIN_BOND, CAP
        );
        work = new NoxWorkSettlement(
            nox, bond, NoxJury(juryAddr), treasury, timelock, guardian, FEE_BPS, JURY_FEE, CAP
        );
        jury = new NoxJury(bond, address(work), clients);
        registry = new NoxReleaseRegistry(
            nox, bond, jury, treasury, timelock, guardian, JURY_FEE, ANCHOR_STAKE
        );
        proofs = new NoxProofBounty(nox, bond, jury, treasury, timelock, guardian, JURY_FEE);
        vm.stopPrank();
    }

    function setUp() public override {
        super.setUp();
        exempt();
        string[] memory lines = vm.split(
            vm.readFile("../../../userland/nonos_nox_meter/tests/fixtures/meter_devnet.txt"), "\n"
        );
        for (uint256 i; i < lines.length; ++i) {
            if (bytes(lines[i]).length == 0) continue;
            string[] memory kv = vm.split(lines[i], " ");
            fixture[kv[0]] = vm.parseBytes(string.concat("0x", kv[1]));
        }
    }

    function _payer() private view returns (address) {
        return address(bytes20(fixture["payer"]));
    }

    function test_theDevnetDeploymentLandsWhereTheMeterLooks() public view {
        assertEq(address(work), SETTLEMENT_AT);
        assertEq(address(bytes20(fixture["nox"])), address(NOX));
        assertEq(block.chainid, 31_337);
    }

    function test_theMetersOwnBytesOpenAndSettleAChannel() public {
        address payer = _payer();
        mint(payer, 100 ether);
        vm.prank(payer);
        (bool ok,) = address(NOX).call(fixture["approve"]);
        assertTrue(ok);
        vm.prank(payer);
        bytes memory ret;
        (ok, ret) = address(work).call(fixture["open"]);
        assertTrue(ok);
        bytes32 channelId = abi.decode(ret, (bytes32));
        assertEq(work.deposited(channelId), 100 ether);
        (ok,) = address(work).call(fixture["settle"]);
        assertTrue(ok);
        assertEq(work.settled(channelId), 7 ether);
        assertEq(work.credit(PAYEE), 6.65 ether);
        assertTrue(balanceSheet());
    }
}
