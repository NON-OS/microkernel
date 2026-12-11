// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {INoxMachineBond} from "../../src/interfaces/INoxMachineBond.sol";
import {NoxFlow} from "../../src/lib/NoxFlow.sol";
import {NoxJury} from "../../src/NoxJury.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";

/// @notice Test only: the reference bond with machines enrolled without a
/// quote, on a release taken as published, for the seeded draw comparison
/// against the Vyper set (nox/vyper/tests/test_differential_draw.py).
contract DrawBondHarness is NoxMachineBond {
    constructor(IERC20 nox_, address settlement_, address jury_, uint256 minBond_)
        NoxMachineBond(
            nox_,
            msg.sender,
            settlement_,
            jury_,
            new address[](0),
            msg.sender,
            msg.sender,
            minBond_,
            type(uint256).max
        )
    {}

    /// @dev As registration does after the quote: a new slot, the bond
    /// pulled from the caller and warming for WARMUP.
    function enrol(bytes32 machineId, address owner, bytes32 release_, uint256 amount) external {
        if (machines[machineId].status != Status.None) revert AlreadyRegistered(machineId);
        releases[release_].published = true;
        uint32 slot = ++slots;
        _touch(machineId);
        Machine storage m = machines[machineId];
        (m.operator, m.owner, m.slot, m.attestations) = (owner, owner, slot, 1);
        (m.status, m.release, m.bond) = (Status.Active, release_, amount);
        machineAtSlot[slot] = machineId;
        attestedRelease[machineId][0] = release_;
        totalBonded += amount;
        _weighIn(machineId, amount);
        _rebase(m);
        NoxFlow.pull(nox, msg.sender, amount);
    }

    /// @dev What a machine owes its seats, set directly: no flow of the
    /// bond leaves seat bond owed on a machine with nothing locked.
    function setOwing(bytes32 machineId, uint256 owed, uint256 debt) external {
        _setOwing(machineId, owed, debt);
    }
}

/// @notice Test only: the reference jury drawing from a seed the test sets,
/// so both juries of the comparison draw from one seed.
contract SeededJury is NoxJury {
    bytes32 public fixedSeed;

    constructor(INoxMachineBond bond_, address settlement_)
        NoxJury(bond_, settlement_, new address[](0))
    {}

    function setSeed(bytes32 seed) external {
        fixedSeed = seed;
    }

    function _seed(bytes32 juryId, Panel storage p, bytes32 hash)
        internal
        view
        override
        returns (bytes32)
    {
        if (fixedSeed != bytes32(0)) return fixedSeed;
        return super._seed(juryId, p, hash);
    }
}
