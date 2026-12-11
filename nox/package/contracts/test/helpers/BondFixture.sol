// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {DrawTree} from "../../src/lib/DrawTree.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {MockNox} from "./MockNox.sol";
import {QuoteBuilder} from "./QuoteBuilder.sol";
import {StatementSigner} from "./StatementSigner.sol";

/// @notice A bond on a mock NOX with one published release, and helpers to
/// make TPM-backed machines and sign their statements.
abstract contract BondFixture is Test, StatementSigner {
    struct Rig {
        uint256 akKey;
        uint256 opKey;
        address operator;
        address owner;
        bytes32 ekHash;
        bytes32 machineId;
    }

    uint256 internal constant MIN_BOND = 1_000 ether;
    bytes32 internal constant DIGEST = keccak256("pcr digest of release 0.9.3");

    IERC20 internal nox;
    NoxMachineBond internal bond;
    address internal timelock = makeAddr("timelock");
    address internal guardian = makeAddr("guardian");
    address internal treasury = makeAddr("treasury");
    address internal settlementAddr = makeAddr("settlement");
    address internal juryAddr = makeAddr("jury");
    bytes32 internal release;
    uint256 internal rigs;

    function setUp() public virtual {
        clock();
        nox = token();
        deploy();
        bytes32 selectHash = sha256(QuoteBuilder.selection());
        vm.prank(timelock);
        release = bond.publishRelease(selectHash, DIGEST, keccak256("manifest"));
    }

    /// @dev Into the next bond epoch, where the jury draw sees every bond
    /// change made before (review J1).
    function nextEpoch() internal {
        vm.roll((block.number / DrawTree.EPOCH_BLOCKS + 1) * DrawTree.EPOCH_BLOCKS + 10);
    }

    /// @dev The draw weight the next epoch will read: every bond change made
    /// so far. The block number is put back.
    function liveWeight() internal returns (uint256 w) {
        uint256 b = vm.getBlockNumber();
        vm.roll(b + DrawTree.EPOCH_BLOCKS);
        w = bond.drawWeight();
        vm.roll(b);
    }

    /// @dev The draw weight the J2 rule gives a machine now: its warmed
    /// bond capped at DRAW_CAP_MULT minimum bonds, while Active with warmed
    /// bond at least the minimum and free bond at least the seat lock.
    function ruleWeight(bytes32 id) internal view returns (uint256) {
        INoxMachineBondTypes.Machine memory m = bond.machineOf(id);
        if (m.status != INoxMachineBondTypes.Status.Active) return 0;
        uint256 min_ = bond.minBond();
        uint256 warmed = m.bond - bond.warming(id);
        (uint256 owed, uint256 debt) = bond.owingOf(id);
        uint256 held = m.locked + owed + debt;
        uint256 free = held >= m.bond ? 0 : m.bond - held;
        if (warmed < min_ || free < min_ / 10) return 0;
        uint256 cap_ = bond.DRAW_CAP_MULT() * min_;
        return warmed < cap_ ? warmed : cap_;
    }

    function clock() internal virtual {
        vm.roll(1_000);
        vm.warp(1_800_000_000);
    }

    /// @dev The token every flow moves: a mock here, the real NOX on a fork.
    function token() internal virtual returns (IERC20) {
        return new MockNox();
    }

    function mint(address to, uint256 amount) internal virtual {
        MockNox(address(nox)).mint(to, amount);
    }

    /// @dev The bond alone, with stand-in addresses as its settlement and
    /// jury so tests can act as them.
    function deploy() internal virtual {
        bond = new NoxMachineBond(
            nox,
            treasury,
            settlementAddr,
            juryAddr,
            new address[](0),
            timelock,
            guardian,
            MIN_BOND,
            1_000_000 ether
        );
    }

    function newRig() internal returns (Rig memory g) {
        ++rigs;
        g.akKey = uint256(keccak256(abi.encode("ak", rigs))) % 1e70 + 1;
        (g.operator, g.opKey) = makeAddrAndKey(string.concat("operator", vm.toString(rigs)));
        g.owner = makeAddr(string.concat("owner", vm.toString(rigs)));
        g.ekHash = keccak256(abi.encode("ek", rigs));
        g.machineId = Ids.machine(g.ekHash);
    }

    function registration(Rig memory g)
        internal
        view
        returns (INoxMachineBondTypes.Registration memory r)
    {
        (uint256 x, uint256 y) = vm.publicKeyP256(g.akKey);
        r = INoxMachineBondTypes.Registration({
            ekHash: g.ekHash,
            akX: bytes32(x),
            akY: bytes32(y),
            operator: g.operator,
            owner: g.owner,
            release: release,
            refBlock: uint64(vm.getBlockNumber() - 1)
        });
    }

    function quoteFor(Rig memory g, bytes32 digest)
        internal
        view
        returns (bytes memory q, bytes32 r, bytes32 s)
    {
        uint64 refBlock = uint64(vm.getBlockNumber() - 1);
        bytes32 nonce =
            Ids.quoteNonce(address(bond), g.machineId, g.operator, refBlock, blockhash(refBlock));
        q = QuoteBuilder.standard(nonce, digest);
        (r, s) = vm.signP256(g.akKey, sha256(q));
    }

    function register(Rig memory g, uint256 amount) internal {
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        mint(g.owner, amount);
        vm.startPrank(g.owner);
        nox.approve(address(bond), amount);
        bond.register(registration(g), q, r, s, amount);
        vm.stopPrank();
    }

    /// @dev The owner of a machine adds bond: only it or the operator may.
    function topUp(Rig memory g, uint256 amount) internal {
        mint(g.owner, amount);
        vm.startPrank(g.owner);
        nox.approve(address(bond), amount);
        bond.topUpBond(g.machineId, amount);
        vm.stopPrank();
    }

    function registered(uint256 amount) internal returns (Rig memory g) {
        g = newRig();
        register(g, amount);
    }

    function statement(Rig memory g, uint8 kind, bytes32 subject, uint64 seq, bytes32 body)
        internal
        view
        returns (Statements.Statement memory s)
    {
        s = Statements.Statement(g.machineId, kind, subject, seq, body, release, 0);
    }

    function sign(Rig memory g, Statements.Statement memory st)
        internal
        view
        returns (bytes memory)
    {
        return signTyped(g.opKey, address(bond), st);
    }
}
