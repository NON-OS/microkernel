// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBond} from "./interfaces/INoxMachineBond.sol";
import {JuryResolve} from "./jury/JuryResolve.sol";
import {JuryState} from "./jury/JuryState.sol";

/// @title NoxJury
/// @notice Juries of five bonded machines drawn by bond weight, voting by
/// commit-reveal on whether a result reproduces. It holds no funds: seats
/// are bond locked through NoxMachineBond, and the contract that opened a
/// panel (the settlement or a client) pays from the verdict it is told.
contract NoxJury is JuryResolve {
    constructor(INoxMachineBond bond_, address settlement_, address[] memory clients_)
        JuryState(bond_, settlement_, clients_)
    {}
}
