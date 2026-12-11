// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {NoxProofBounty} from "../../src/NoxProofBounty.sol";
import {NoxReleaseRegistry} from "../../src/NoxReleaseRegistry.sol";
import {NoxWorkSettlement} from "../../src/NoxWorkSettlement.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {AppealWait} from "./AppealWait.sol";
import {BondFixture} from "./BondFixture.sol";

/// @notice Every contract, paired the way a deployment pairs them: the bond
/// is built with the addresses the settlement, jury and registry will be
/// created at, and each refuses to deploy unless the others name it back.
abstract contract WorkFixture is BondFixture, AppealWait {
    uint16 internal constant FEE_BPS = 500;
    uint256 internal constant JURY_FEE = 50 ether;
    uint256 internal constant CAP = 10_000_000 ether;
    uint256 internal constant ANCHOR_STAKE = 100 ether;

    NoxWorkSettlement internal work;
    NoxJury internal jury;
    NoxReleaseRegistry internal registry;
    NoxProofBounty internal proofs;
    mapping(bytes32 => Rig) internal rigOf;
    Rig[] internal city;

    function deploy() internal virtual override {
        uint64 nonce = vm.getNonce(address(this));
        settlementAddr = vm.computeCreateAddress(address(this), nonce + 1);
        juryAddr = vm.computeCreateAddress(address(this), nonce + 2);
        address[] memory clients = new address[](2);
        clients[0] = vm.computeCreateAddress(address(this), nonce + 3);
        clients[1] = vm.computeCreateAddress(address(this), nonce + 4);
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
    }

    function funded(address who, uint256 amount) internal returns (address) {
        mint(who, amount);
        vm.prank(who);
        nox.approve(address(work), type(uint256).max);
        return who;
    }

    function listing(uint8 kind, uint8 model, uint256 price, address payout, bytes32 claim)
        internal
        pure
        returns (IWorkTypes.Listing memory)
    {
        return IWorkTypes.Listing({
            kind: kind,
            priceModel: model,
            unit: keccak256("NONOS.nox.unit.install.v1"),
            price: price,
            payout: payout,
            contentHash: keccak256(abi.encode("sealed tests", kind, model, price)),
            claimHash: claim,
            stake: MIN_BOND / 10,
            salt: bytes32(0)
        });
    }

    function listed(Rig memory g, IWorkTypes.Listing memory l) internal returns (bytes32 id) {
        id = Ids.listing(address(work), g.machineId, l.contentHash, l.salt);
        Statements.Statement memory s =
            statement(g, Statements.LISTING, id, 0, keccak256(abi.encode(l)));
        bytes memory sig = sign(g, s);
        work.list(l, s, sig);
    }

    function balanceSheet() internal view returns (bool) {
        return nox.balanceOf(address(work)) == work.totalCredit() + work.held() + work.pooled();
    }

    /// @dev Registers n bonded machines and waits out their warm-up, so
    /// they can sit on juries.
    function grow(uint256 n) internal {
        uint256 from = city.length;
        for (uint256 i; i < n; ++i) {
            Rig memory g = registered(MIN_BOND);
            rigOf[g.machineId] = g;
            city.push(g);
        }
        vm.warp(vm.getBlockTimestamp() + bond.WARMUP());
        for (uint256 i = from; i < city.length; ++i) {
            bond.warm(city[i].machineId);
        }
    }

    /// @dev decide(), then lets the appeal window pass unappealed.
    function judge(bytes32 juryId, uint256[5] memory votes) internal {
        decide(juryId, votes);
        settleAppeal(jury, juryId);
    }

    /// @dev Draws the panel, has juror i commit and reveal votes[i] (a vote
    /// of type(uint256).max abstains), and resolves.
    function decide(bytes32 juryId, uint256[5] memory votes) internal {
        vm.roll(block.number + 6);
        jury.draw(juryId);
        voteOn(juryId, votes);
    }

    /// @dev decide() for a panel already drawn.
    function voteOn(bytes32 juryId, uint256[5] memory votes) internal {
        INoxJury.Panel memory p = jury.panelOf(juryId);
        for (uint256 i; i < 5; ++i) {
            if (votes[i] == type(uint256).max) continue;
            bytes32 m = p.jurors[i];
            vm.prank(rigOf[m].operator);
            jury.commitVote(juryId, m, Ids.voteCommit(juryId, m, votes[i], bytes32(i)));
        }
        vm.warp(p.commitEnd);
        for (uint256 i; i < 5; ++i) {
            if (votes[i] == type(uint256).max) continue;
            vm.prank(rigOf[p.jurors[i]].operator);
            jury.revealVote(juryId, p.jurors[i], votes[i], bytes32(i));
        }
        vm.warp(p.revealEnd);
        jury.resolve(juryId);
    }

    function all(uint256 v) internal pure returns (uint256[5] memory votes) {
        for (uint256 i; i < 5; ++i) {
            votes[i] = v;
        }
    }
}
