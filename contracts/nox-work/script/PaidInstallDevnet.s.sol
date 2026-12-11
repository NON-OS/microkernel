// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Script} from "forge-std/Script.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {NoxMachineBond} from "../src/NoxMachineBond.sol";
import {NoxWorkSettlement} from "../src/NoxWorkSettlement.sol";
import {INoxMachineBondTypes} from "../src/interfaces/INoxMachineBondTypes.sol";
import {IWorkTypes} from "../src/interfaces/IWorkTypes.sol";
import {Blake3} from "../src/lib/Blake3.sol";
import {Ids} from "../src/lib/Ids.sol";
import {Statements} from "../src/lib/Statements.sol";
import {QuoteBuilder} from "../test/helpers/QuoteBuilder.sol";
import {StatementSigner} from "../test/helpers/StatementSigner.sol";

/// @notice A paid install on the local devnet only (chain 31337, after
/// tools/devnet.sh): the release published and the machine's key enrolled
/// by the devnet timelock, a machine registered from a kernel-bound quote,
/// an app listed behind it, and a buyer paying for it. The attestation and
/// operator keys are derived from fixed labels for this test and exist
/// nowhere else. Every step is a real transaction on the local fork.
contract PaidInstallDevnet is Script, StatementSigner {
    IERC20 internal constant NOX = IERC20(0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA);
    NoxMachineBond internal constant BOND =
        NoxMachineBond(0x5FbDB2315678afecb367f032d93F642f64180aa3);
    NoxWorkSettlement internal constant WORK =
        NoxWorkSettlement(0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512);
    address internal constant TIMELOCK = 0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266;
    address internal constant OWNER = 0x70997970C51812dc3A010C7d01b50e0d17dc79C8;
    address internal constant BUYER = 0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC;
    bytes32 internal constant DIGEST = keccak256("devnet release 0.9.3 pcr digest");
    uint256 internal constant PRICE = 25 ether;

    error NotDevnet(uint256 chainId);

    function run() external {
        if (block.chainid != 31_337) revert NotDevnet(block.chainid);
        uint256 akKey = uint256(keccak256("devnet attestation key")) % 1e70;
        (address operator, uint256 opKey) = makeAddrAndKey("devnet operator");
        (uint256 x, uint256 y) = vm.publicKeyP256(akKey);
        INoxMachineBondTypes.Registration memory r = INoxMachineBondTypes.Registration(
            keccak256("devnet ek"),
            bytes32(x),
            bytes32(y),
            operator,
            OWNER,
            bytes32(0),
            uint64(block.number - 1)
        );
        vm.startBroadcast(TIMELOCK);
        r.release =
            BOND.publishRelease(sha256(QuoteBuilder.selection()), DIGEST, keccak256("manifest"));
        BOND.setEnrolRoot(Ids.enrolLeaf(r.ekHash, r.akX, r.akY), true);
        vm.stopBroadcast();

        INoxMachineBondTypes.Posture memory p =
            INoxMachineBondTypes.Posture(keccak256("devnet capsule registry"), 1, true, 0, 0);
        bytes memory quote = QuoteBuilder.standard(_bound(r, p), DIGEST);
        (bytes32 sr, bytes32 ss) = vm.signP256(akKey, sha256(quote));
        vm.startBroadcast(OWNER);
        NOX.approve(address(BOND), 1_000 ether);
        bytes32 machine = BOND.registerBound(r, p, quote, sr, ss, new bytes32[](0), 1_000 ether);
        IWorkTypes.Listing memory l = IWorkTypes.Listing(
            1, 1, keccak256("install"), PRICE, OWNER, keccak256("sealed tests"), 0, 100 ether, 0
        );
        bytes32 id = Ids.listing(address(WORK), machine, l.contentHash, l.salt);
        Statements.Statement memory s = Statements.Statement(
            machine, Statements.LISTING, id, 0, keccak256(abi.encode(l)), r.release, 0
        );
        WORK.list(l, s, signTyped(opKey, address(BOND), s));
        vm.stopBroadcast();

        vm.startBroadcast(BUYER);
        NOX.approve(address(WORK), PRICE);
        WORK.buy(id, PRICE);
        vm.stopBroadcast();
    }

    function _bound(
        INoxMachineBondTypes.Registration memory r,
        INoxMachineBondTypes.Posture memory p
    ) private view returns (bytes32) {
        bytes32 nonce = Ids.quoteNonce(
            address(BOND), Ids.machine(r.ekHash), r.operator, r.refBlock, blockhash(r.refBlock)
        );
        return Blake3.hash(
            abi.encodePacked(
                "nonos.attest.bind.v3",
                nonce,
                p.registryRoot,
                p.dmaVendor,
                p.dmaEnforcing,
                p.unconfinedGrants,
                p.identityDevices
            )
        );
    }
}
