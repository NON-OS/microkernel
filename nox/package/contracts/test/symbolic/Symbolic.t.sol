// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {DrawTree} from "../../src/lib/DrawTree.sol";
import {FeeSplit} from "../../src/lib/FeeSplit.sol";
import {QuoteParser} from "../../src/lib/QuoteParser.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {QuoteBuilder} from "../helpers/QuoteBuilder.sol";

/// @notice Properties proven for every input by halmos (INVARIANTS.md,
/// symbolic properties). Run with: halmos --contract SymbolicTest
contract SymbolicTest is Test {
    using DrawTree for DrawTree.Tree;

    DrawTree.Tree internal tree;

    /// The cap (fee at most a tenth of the amount) is a 256-bit nonlinear
    /// product the solver does not close; PrimitivesTest fuzzes it instead.
    function check_feePartsSumExactlyToTheFee(uint128 fee) public pure {
        FeeSplit.Parts memory p = FeeSplit.parts(fee);
        assert(p.fee == fee);
        assert(p.treasury + p.creators + p.work == p.fee);
        assert(p.work >= p.creators && p.creators >= p.treasury);
    }

    function check_equivocationIsExactlyOneSlotTwoBodies(
        Statements.Statement calldata a,
        Statements.Statement calldata b
    ) public pure {
        bool sameSlot = a.machineId == b.machineId && a.kind == b.kind && a.subject == b.subject
            && a.seq == b.seq;
        assert(Statements.equivocate(a, b) == (sameSlot && a.body != b.body));
    }

    function check_findReturnsTheSlotHoldingTheTarget(
        uint64 w1,
        uint64 w2,
        uint64 w3,
        uint64 w4,
        uint256 target
    ) public {
        tree.add(1, w1);
        tree.add(2, w2);
        tree.add(3, w3);
        tree.add(4, w4);
        vm.roll(block.number + DrawTree.EPOCH_BLOCKS);
        vm.assume(target < tree.startTotal());
        uint256 slot = tree.find(target);
        uint256[5] memory w = [0, uint256(w1), w2, w3, w4];
        assert(slot >= 1 && slot <= 4);
        assert(tree.prefix(slot) - w[slot] <= target && target < tree.prefix(slot));
    }

    function check_quoteRefusesAnyOtherMagic(bytes4 magic) public view {
        vm.assume(magic != 0xff544347);
        bytes memory q = QuoteBuilder.standard(bytes32(uint256(1)), bytes32(uint256(2)));
        for (uint256 i; i < 4; ++i) {
            q[i] = magic[i];
        }
        try this.parse(q) {
            assert(false);
        } catch (bytes memory err) {
            // forge-lint: disable-next-line(unsafe-typecast)
            assert(bytes4(err) == QuoteParser.QuoteMalformed.selector);
        }
    }

    function parse(bytes calldata q) external pure returns (QuoteParser.Quote memory) {
        return QuoteParser.parse(q);
    }
}
