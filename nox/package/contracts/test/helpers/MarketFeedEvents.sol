// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury as J} from "../../src/interfaces/INoxJury.sol";
import {INoxMachineBondTypes as B} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {IWorkEvents as W} from "../../src/interfaces/IWorkEvents.sol";

/// @notice The eighteen events the market feed reads (abi/market_feed.md),
/// in settle_proto's market::SIGNATURES order: the settlement's six (0 to
/// 5), the jury's five (6 to 10), the bond's four (11 to 14) and the proof
/// bounty's three (15 to 17). Their selectors come from the contracts' own
/// declarations, so the fixture follows them.
abstract contract MarketFeedEvents {
    bytes32[18] internal FEED = [
        W.Listed.selector,
        W.Delisted.selector,
        W.OrderClosed.selector,
        W.BountyPosted.selector,
        W.BountyClosed.selector,
        W.FeeTaken.selector,
        J.JuryOpened.selector,
        J.JuryDrawn.selector,
        J.Verdict.selector,
        J.JuryFailed.selector,
        J.VerdictFinal.selector,
        B.Registered.selector,
        B.Slashed.selector,
        B.ExitRequested.selector,
        B.BondChanged.selector,
        P.Posted.selector,
        P.Won.selector,
        P.Unmet.selector
    ];

    /// @dev The feed's bit for `topic0` among its events lo to hi - 1, the
    /// ones its contract declares, or 0 when the feed does not read it.
    function bitIn(bytes32 topic0, uint256 lo, uint256 hi) internal view returns (uint256) {
        for (uint256 i = lo; i < hi; ++i) {
            if (FEED[i] == topic0) return 1 << i;
        }
        return 0;
    }
}
