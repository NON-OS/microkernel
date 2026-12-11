// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity ^0.8.20;

import {VyperBytecode} from "../src/VyperBytecode.sol";

interface ILedger {
    function split(uint256 amount) external pure returns (uint256, uint256, uint256, uint256);
    function cap_at(uint256 t) external view returns (uint256);
    function team() external view returns (address);
    function held() external view returns (uint256);
}

interface IVm {
    function prank(address sender) external;
}

/// @notice halmos checks of the compiled ledger bytecode for every input:
/// formal/Formal/Nox/Fee.lean (the split), Cap.lean (the cap schedule) and
/// Privilege.lean (no caller changes a parameter).
contract LedgerSymbolic {
    uint256 internal constant YEAR = 31536000;
    uint256 internal constant CAP_START = 10 ** 24;
    uint256 internal constant CAP_CEILING = 10 ** 27;
    address internal constant TEAM = address(0xbeef);
    IVm internal constant VM = IVm(address(uint160(uint256(keccak256("hevm cheat code")))));
    ILedger internal ledger;
    uint256 internal genesis;

    function setUp() public {
        address token = _deploy(abi.encodePacked(VyperBytecode.TEST_TOKEN, abi.encode(uint256(0))));
        ledger = ILedger(_deploy(abi.encodePacked(
            VyperBytecode.LEDGER_HARNESS, abi.encode(token, TEAM, CAP_START, CAP_CEILING)
        )));
        genesis = block.timestamp;
    }

    function _deploy(bytes memory code) internal returns (address a) {
        assembly {
            a := create(0, add(code, 0x20), mload(code))
        }
        require(a != address(0), "deploy failed");
    }

    /// split_sum: every amount; the parts sum to a tenth of it. One
    /// property per check keeps each solver query small. The arithmetic
    /// below cannot wrap: fee < 2^256 / 10 and every part is at most fee.
    function check_split_sum(uint256 amount) public view {
        (uint256 fee, uint256 work, uint256 creators, uint256 team) = ledger.split(amount);
        unchecked {
            assert(fee == amount / 10 && work + creators + team == fee);
        }
    }

    /// team_bounds: the team's part is 30% of the fee, under one wei short.
    function check_split_team(uint256 amount) public view {
        (uint256 fee,,, uint256 team) = ledger.split(amount);
        unchecked {
            assert(10 * team <= 3 * fee && 3 * fee < 10 * team + 10);
        }
    }

    /// creators_bounds: the creators' part is 20% of the fee.
    function check_split_creators(uint256 amount) public view {
        (uint256 fee,, uint256 creators,) = ledger.split(amount);
        unchecked {
            assert(10 * creators <= 2 * fee && 2 * fee < 10 * creators + 10);
        }
    }

    /// work_bounds: the work pool's part is 50% of the fee, at most 1.8 wei over.
    function check_split_work(uint256 amount) public view {
        (uint256 fee, uint256 work,,) = ledger.split(amount);
        unchecked {
            assert(5 * fee <= 10 * work && 10 * work <= 5 * fee + 18);
        }
    }

    /// Control, not a claim: the work part reaches 1.5 wei over half the fee
    /// (amount 30), so a bound of 1.4 is false. tools/run_halmos.sh requires
    /// a counterexample here from the solver command the wide checks use.
    function control_split_work_bound(uint256 amount) public view {
        (uint256 fee, uint256 work,,) = ledger.split(amount);
        unchecked {
            assert(10 * work <= 5 * fee + 14);
        }
    }

    /// The bytecode computes exactly the parts Fee.lean defines (parts,
    /// feeOf), so every bound Lean proves of them holds of the bytecode.
    function check_split_is_lean_parts(uint256 amount) public view {
        (uint256 fee, uint256 work, uint256 creators, uint256 team) = ledger.split(amount);
        uint256 f = amount / 10;
        assert(fee == f && team == f * 3 / 10 && creators == f / 5);
        assert(work == f - f * 3 / 10 - f / 5);
    }

    /// capAt_le_ceiling and the start as a floor, at every time.
    function check_cap_bounds(uint256 dt) public view {
        uint256 c = ledger.cap_at(genesis + (dt >> 1));
        assert(CAP_START <= c && c <= CAP_CEILING);
    }

    /// capAt_mono: the cap never shrinks.
    function check_cap_monotone(uint256 a, uint256 b) public view {
        a >>= 1;
        b >>= 1;
        if (a > b) (a, b) = (b, a);
        assert(ledger.cap_at(genesis + a) <= ledger.cap_at(genesis + b));
    }

    /// One more year doubles the cap, up to the ceiling.
    function check_cap_doubles(uint256 dt) public view {
        uint256 t = genesis + (dt >> 2);
        uint256 c = ledger.cap_at(t);
        uint256 twice = 2 * c < CAP_CEILING ? 2 * c : CAP_CEILING;
        assert(ledger.cap_at(t + YEAR) == twice);
    }

    /// No caller changes a parameter, through any state-changing function
    /// with any arguments or through any unknown selector. The selector is
    /// enumerated concretely (vyper dispatches through a jump table, which
    /// a symbolic selector cannot follow); the arguments are symbolic.
    function check_no_caller_changes_parameters(address caller, uint8 which, bytes32[4] calldata args)
        public
    {
        bytes4 sel = _selector(which);
        address team = ledger.team();
        uint256 c0 = ledger.cap_at(genesis);
        uint256 c9 = ledger.cap_at(genesis + 9 * YEAR);
        VM.prank(caller);
        (bool ok,) = address(ledger).call(abi.encodePacked(sel, args));
        ok;
        assert(ledger.team() == team);
        assert(ledger.cap_at(genesis) == c0 && ledger.cap_at(genesis + 9 * YEAR) == c9);
    }

    /// Branches on `which` so each path carries one concrete selector.
    function _selector(uint8 which) internal pure returns (bytes4) {
        if (which == 0) return bytes4(keccak256("withdraw_credit(address)"));
        if (which == 1) return bytes4(keccak256("claim_pool(uint8,uint256,address)"));
        if (which == 2) return bytes4(keccak256("roll_pool(uint8,uint256)"));
        if (which == 3) return bytes4(keccak256("hold(uint256)"));
        if (which == 4) return bytes4(keccak256("settle(uint256,address,address,address)"));
        if (which == 5) return bytes4(keccak256("refund(address,uint256)"));
        return bytes4(0xdeadbeef);
    }
}
