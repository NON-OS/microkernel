// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity ^0.8.20;

import {VyperBytecode} from "../src/VyperBytecode.sol";

interface IReward {
    function join(address who, uint256 amount) external;
    function slash(address who, address prover) external;
    function harvest(address who) external;
    function pending(address who) external view returns (uint256);
    function reserved() external view returns (uint256);
    function undistributed() external view returns (uint256);
    function credit(address who) external view returns (uint256);
    function totalBonded() external view returns (uint256);
    function held() external view returns (uint256);
}

/// @notice halmos checks of the compiled slash-share accounting
/// (bond_reward.vy through its harness) for every bond up to 2^64 wei, about
/// 18.4 NOX: a bound for the solver, not a property of the contract. Larger
/// amounts rest on formal/Formal/Nox/Reward.lean, proved over unbounded
/// naturals, and on the fuzzed runs of tests/test_bond_reward.py and
/// tests/test_bond_invariant.py. Checked: Covered after a distribution and
/// after harvests, and every token accounted for. A harvest that took more
/// than was reserved would revert on the subtraction, so a check that
/// reaches its asserts has also shown no harvest overdraws.
contract BondRewardSymbolic {
    address internal constant A = address(0xa1);
    address internal constant B = address(0xb2);
    address internal constant C = address(0xc3);
    address internal constant D = address(0xd4);
    address internal constant PROVER = address(0x9);
    address internal constant TREASURY = address(0xdEaD);
    IReward internal r;

    function setUp() public {
        bytes memory code = VyperBytecode.BOND_REWARD_HARNESS;
        address a;
        assembly {
            a := create(0, add(code, 0x20), mload(code))
        }
        require(a != address(0), "deploy failed");
        r = IReward(a);
    }

    function _accounted() internal view {
        uint256 credits = r.credit(A) + r.credit(B) + r.credit(C) + r.credit(D) + r.credit(PROVER)
            + r.credit(TREASURY);
        assert(r.held() == r.totalBonded() + credits + r.reserved() + r.undistributed());
    }

    /// Reward.distribute: a slash spread over two bonds leaves both
    /// pending harvests within what was reserved.
    function check_a_slash_is_covered(uint64 a, uint64 b, uint64 c) public {
        require(a > 0 && b > 0 && c > 0);
        r.join(A, a);
        r.join(B, b);
        r.join(C, c);
        r.slash(C, PROVER);
        assert(r.pending(A) + r.pending(B) <= r.reserved());
        _accounted();
    }

    /// Reward.harvest: harvests between two slashes are paid from what was
    /// reserved, and what stays reserved still covers what is pending.
    function check_harvests_between_slashes(uint64 a, uint64 b, uint64 c, uint64 d) public {
        require(a > 0 && b > 0 && c > 0 && d > 0);
        r.join(A, a);
        r.join(B, b);
        r.join(C, c);
        r.join(D, d);
        r.slash(C, PROVER);
        r.harvest(A);
        r.slash(D, PROVER);
        r.harvest(A);
        assert(r.pending(A) + r.pending(B) <= r.reserved());
        r.harvest(B);
        _accounted();
    }
}
