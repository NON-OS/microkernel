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
    function burned() external view returns (uint256);
}

interface IMint {
    function mint(address to, uint256 amount) external;
    function totalSupply() external view returns (uint256);
}

/// @notice halmos checks of the compiled slash-share accounting
/// (bond_reward.vy through its harness), split so each finishes: one slash
/// per check, two or three stakers, and the two claims (Covered: pending
/// harvests within what is reserved; every token accounted for) in separate
/// checks. Bonds are uint64, up to about 18.4 NOX: a bound for the solver,
/// not a property of the contract. The harness has no loops, so no loop
/// bound applies. Larger amounts and any number of slashes rest on
/// formal/Formal/Nox/Reward.lean, proved over unbounded naturals, and on the
/// fuzzed runs of tests/test_bond_reward.py and tests/test_bond_invariant.py.
/// A harvest that took more than was reserved would revert on the
/// subtraction, so a check that reaches its asserts has also shown no
/// harvest overdraws.
contract BondRewardSymbolic {
    address internal constant A = address(0xa1);
    address internal constant B = address(0xb2);
    address internal constant C = address(0xc3);
    address internal constant D = address(0xd4);
    address internal constant PROVER = address(0x9);
    IReward internal r;
    IMint internal token;

    function setUp() public {
        token = IMint(_deploy(abi.encodePacked(VyperBytecode.TEST_TOKEN, abi.encode(uint256(0)))));
        r = IReward(_deploy(abi.encodePacked(VyperBytecode.BOND_REWARD_HARNESS, abi.encode(address(token)))));
        token.mint(address(r), 2 ** 128);
    }

    function _deploy(bytes memory code) internal returns (address a) {
        assembly {
            a := create(0, add(code, 0x20), mload(code))
        }
        require(a != address(0), "deploy failed");
    }

    function _accounted() internal view {
        uint256 credits = r.credit(A) + r.credit(B) + r.credit(C) + r.credit(D) + r.credit(PROVER);
        assert(r.held() == r.totalBonded() + credits + r.reserved() + r.undistributed());
        assert(token.totalSupply() == 2 ** 128 - r.burned());
    }

    function _two(uint64 a, uint64 c) internal {
        require(a > 0 && c > 0);
        r.join(A, a);
        r.join(C, c);
        r.slash(C, PROVER);
    }

    function _three(uint64 a, uint64 b, uint64 c) internal {
        require(a > 0 && b > 0 && c > 0);
        r.join(A, a);
        r.join(B, b);
        r.join(C, c);
        r.slash(C, PROVER);
    }

    /// Two stakers, one slashed: the survivor's share is within the reserve.
    function check_slash_two_covered(uint64 a, uint64 c) public {
        _two(a, c);
        assert(r.pending(A) <= r.reserved());
    }

    /// Control, not a claim: the share of the survivor can equal the
    /// reserve, so a strict bound is false. tools/run_halmos.sh requires
    /// that the solver command the wide checks use does not prove it. On
    /// this harness the integer solver of z3 proves a true claim but gives
    /// no model for a false one: it answers unknown, which halmos reports
    /// as a timeout.
    function control_slash_two_strict(uint64 a, uint64 c) public {
        _two(a, c);
        assert(r.pending(A) < r.reserved());
    }

    function check_slash_two_accounted(uint64 a, uint64 c) public {
        _two(a, c);
        _accounted();
    }

    /// Three stakers, one slashed: both survivors' shares together.
    function check_slash_three_covered(uint64 a, uint64 b, uint64 c) public {
        _three(a, b, c);
        assert(r.pending(A) + r.pending(B) <= r.reserved());
    }

    function check_slash_three_accounted(uint64 a, uint64 b, uint64 c) public {
        _three(a, b, c);
        _accounted();
    }

    /// Two stakers, one slashed, the survivor harvests: nothing left owed
    /// beyond the reserve, and every token accounted for.
    function check_harvest_two_covered(uint64 a, uint64 c) public {
        _two(a, c);
        r.harvest(A);
        assert(r.pending(A) <= r.reserved());
    }

    /// The last active staker slashed: half to the prover, the rest burned
    /// (review T1), every token accounted for.
    function check_slash_last_burns(uint64 c) public {
        require(c > 0);
        r.join(C, c);
        r.slash(C, PROVER);
        assert(r.credit(PROVER) == c / 2 && r.burned() == c - c / 2);
        _accounted();
    }

    function check_harvest_two_accounted(uint64 a, uint64 c) public {
        _two(a, c);
        r.harvest(A);
        _accounted();
    }
}
