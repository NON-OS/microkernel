# Invariants

Each invariant names the tests that hold it. Every test is under `test/`;
`forge test --match-test <name>` runs one. Invariant tests (`invariant_*`)
run the stateful fuzzer of the forge through the handlers in `test/invariant/`,
which call the external functions at random and move time.
`tools/named_tests.py` fails if a test named on this page does not exist.

## Core contracts

| Id | Invariant | Held by |
|---|---|---|
| I1 Bond solvency | `NOX.balanceOf(bond)` = sum of bonds + sum of credit + undistributed reward dust | `invariant_bondSolvencyAndLocks`, `invariant_bondSolventUnderForfeits`, `invariant_bondSolventUnderSlashesAndForfeits` |
| I2 Settlement solvency | `NOX.balanceOf(settlement)` = `held` + `pooled` + `totalCredit`, with `held` the open channels, escrowed prices, open bounties and dispute deposits | `invariant_settlementBalanceSheet` |
| I3 No mint | no contract raises the NOX supply or holds more NOX than was transferred in | `invariant_noMint` |
| I4 Pull only | NOX leaves a contract only through `withdrawCredit` (all five) or `claimPool`, each paying at most the recorded balance of the caller and zeroing it first | `tools/pull_only.py`, `test_withdrawCreditRefusesNothingAndZeroAddress`, `test_attack_aPayeeReenteringTheSettlementIsPaidOnce` |
| I5 Fee cap | `fee <= amount * 1000 / 10000`; the treasury, creator and work parts sum exactly to the fee | `check_feePartsSumExactlyToTheFee`, `check_theFeeIsAtMostATenthUnderTheCap`, `tools/fee_cap_proof.py`, `testFuzz_feePartsSumAndStayUnderTheCap`, `test_theFeeNeverExceedsTenPercent` |
| I6 Fee change | `feeBps` and the parameters of the bond change only by a call from the timelock | `testFuzz_onlyTheTimelockChangesTheFee`, `invariant_theFeeNeverMovesWithoutTheTimelock`, `invariant_bondParametersNeverMoveWithoutTheTimelock`, `test_onlyTheTimelockSetsTheSettlementsFees`, `test_theGuardianCannotChangeParametersOrTakeFunds` |
| I7 Pool exhaustion | per epoch and pool, the sum claimed is at most the pot, and no account claims twice | `testFuzz_aPoolPaysAtMostItsPotInAnyClaimOrder`, `test_creatorsShareTheirPoolByFeesPaidOnceTheEpochEnds`, `test_washBuyingRecoversAtMostAFifthOfTheFee` |
| I8 Lock bound | for every machine, `locked <= bond` | `invariant_bondSolvencyAndLocks`, `invariant_bondSolventUnderForfeits`, `invariant_bondSolventUnderSlashesAndForfeits`, `test_locksNeedFreeBondAnActiveMachineAndALocker` |
| I9 Exit | no withdrawal before `exitAt` or while `locked > 0`; `exitAt` is the request time plus 21 days | `test_lockedBondCannotLeave`, `test_exitWaitsTwentyOneDaysThenPaysTheOwner`, `test_aBondLeavesTwentyOneDaysAfterExit` |
| I10 Slash once | a machine is slashed at most once; afterwards its bond, weight and locks are zero and its EK cannot register again | `test_aMachineIsSlashedOnceAndItsTpmNeverReturns`, `test_slashVoidsLocksAndLaterUnlocksAreHarmless` |
| I11 Draw weight | the total of the draw tree equals the bond of Active machines less their warming bond, and every prefix sum agrees with a naive recomputation | `invariant_bondSolvencyAndLocks`, `check_findReturnsTheSlotHoldingTheTarget`, `testFuzz_findAndPrefixMatchNaive` |
| I12 One TPM | no two machines share an EK hash | `test_oneTpmIsOneMachine` |
| I13 Monotone settle | `settled` never decreases or exceeds `deposited`; neither changes after `close` | `invariant_channelsNeverOverSettle`, `test_settlePaysTheDifferenceAndSkipsStaleVouchers` |
| I14 Voucher authority | the signature of only the payer moves `settled` | `test_refusesAVoucherAboveTheDepositOrNotByThePayer`, `test_payPerUseThroughTheMetersVoucher` |
| I15 Five distinct jurors | a panel is five distinct, non-excluded machines, each with its seat locked until its seats are settled | `testFuzz_aPanelIsFiveDistinctLockedJurorsNotTheSeller`, `test_theSellerNeverSitsOnItsOwnJury` |
| I16 Verdict determinism | the outcome is a function of the revealed votes, and a reveal equals its commit | `testFuzz_theVerdictIsTheMajorityAndRepeats`, `test_tooFewRevealsRedrawsOnceThenFailsAndRefunds` |
| I17 Guardian powerlessness | no guardian call changes a balance, credit, bond or lock; a pause never blocks `withdrawCredit`, `withdrawBond`, `settle`, `close`, `confirm`, `collect`, `lapseBounty`, `resolve` or `claimPool` | `test_theGuardianMovesNothing`, `test_pauseStopsInflowsButNeverExits` |
| I18 Caps | no inflow raises the bond `totalBonded` or the settlement `held` above the cap in force; the jury, registry and proof bounty have no cap | `test_heldFundsNeverPassTheCap`, `test_refusesASmallBondAndOneOverTheCap` |
| I19 Warm-up | bond registered or topped up less than `WARMUP` ago has no draw weight; draw weight plus warming equals active bond | `invariant_warmingBondIsNeverDrawn`, `invariant_bondSolvencyAndLocks`, `test_newBondWeighsInTheDrawOnlyAfterItsWarmUp`, `test_anExitTakesOutWarmAndWarmingBondAlike`, `test_registersAMachineFromItsQuote` |
| I20 Kept seats | when a panel is final, or fails for want of reveals, each juror that did not reveal the final outcome loses `min(seat, free bond)` to those that did; total bond falls by exactly what is taken, and every seat is released | `test_theMinorityForfeitsItsSeatsToTheMajority`, `test_tooFewRevealsChargesTheSilentAndRedraws`, `test_aReversalRefundsTheAppellantAndChargesTheFirstMajority`, `test_aForfeitTakesWarmingBondFirst`, `test_aSlashedJurorGivesNothing`, `testFuzz_anAppealEndsFinalSolventAndUnlocked` |
| I21 Appeal custody | the NOX of the jury equals its held deposits plus its credit; a verdict reaches its client exactly once, when final | `invariant_juryHoldsItsDepositsAndCredit`, `invariant_juryHoldsItsDepositsAndCreditUnderAppeals`, `testFuzz_anAppealEndsFinalSolventAndUnlocked`, `test_theClientHearsTheVerdictOnlyAfterTheWindow`, `test_anAppealReversesAVerdictOnTheLiveToken` |

halmos also proves that the quote parser refuses any other magic
(`check_quoteRefusesAnyOtherMagic`) and that equivocation is exactly one
slot with two bodies (`check_equivocationIsExactlyOneSlotTwoBodies`).

## NoxProofBounty

| Id | Invariant | Held by |
|---|---|---|
| P1 | a post pulls reward and jury fee whole | `test_aPostPullsTheRewardAndTheJuryFeeWhole` |
| P2 | a post needs a future commit deadline, a reveal window of at least a day and a reward | `test_refusesBadWindowsAndAZeroReward` |
| P3 | a commit is that of the operator, once per machine per bounty, and locks a seat | `test_aCommitLocksASeatAndIsTheOperatorsOnce` |
| P4 | at most 8 claims, none after the commit deadline | `test_atMostEightClaimsAndNoneAfterTheDeadline` |
| P5, P6 | a reveal opens its own commitment, in the reveal window, once; another claimant cannot reveal it | `test_aRevealMustMatchItsOwnCommitInTheWindow` |
| P7 | no judging before the reveal deadline, and once only | `test_noJudgingBeforeTheRevealWindowEnds`, `test_onlyTheJuryReportsAndOnlyOnceJudging` |
| P8 | no revealed proof returns reward and fee to the poster | `test_noRevealedProofReturnsEverythingToThePoster` |
| P9, P10 | the earliest revealed passing proof wins; an unrevealed claim never does; no claimant is a juror | `test_theEarliestRevealedPassingProofWins` |
| P11 | no passing proof returns the reward; the winning jurors are paid | `test_noPassingProofReturnsTheRewardAndPaysTheJury` |
| P12 | a failed jury returns reward and fee | `test_aFailedJuryReturnsRewardAndFee` |
| P13 | only the jury reports a verdict; NOX leaves only by `withdrawCredit`, whole | `test_onlyTheJuryReportsAndOnlyOnceJudging`, `test_theWinnerWithdrawsWhole` |
| P14 | `balanceOf(bounties) = totalCredit + held` | `invariant_proofBalanceSheet` |
| P15, P16 | `held` is the reward and fee of every open bounty, and every bond lock it holds is a claim on one | `invariant_heldAndLocksAreTheOpenBounties` |
| P17 | the guardian pauses posts and commits, never a reveal, a judgement or a withdrawal | `test_theGuardianPausesPostsAndCommitsButNeverAReveal` |
| P18 | the operator of only a machine sets its seal key | `test_onlyItsOperatorSetsASealKey` |
| P19 | only the poster seals, once per panel, only a drawn panel of its bounty, each wrap 80 bytes or empty for a keyless juror | `test_aSealGoesOnceToTheDrawnPanelFromThePoster`, `test_aWrapIsTheEightyBytesUserlandMakes` |
| P20 | no seal after the commit window of the panel, or on a public bounty | `test_noSealAfterThePanelsCommitWindow`, `test_aPublicBountyIsNeverSealed` |
| P21 | a sealed bounty pays the earliest passing claim | `test_aSealedBountyPaysTheEarliestPassingClaim` |
| P22 | an unsealed panel, or a verdict with bit 7, pays the revealed claimants, never the poster | `test_anUnsealedPanelPaysTheRevealedClaimants`, `test_aSealTheJuryCannotOpenPaysTheRevealedClaimants` |
| P23 | a sealed bounty takes at most 7 claims | `test_aSealedBountyTakesAtMostSevenClaims` |
| P24 | a jury that fails on an unsealed bounty pays the claimants, and the fee to the treasury | `test_aFailedJuryOnAnUnsealedBountyPaysTheClaimantsNotThePoster` |
| P25 | an appeal panel is sealed under its own id, and its verdict is final | `test_anAppealPanelIsSealedLikeTheFirst` |

## NoxReleaseRegistry

| Id | Invariant | Held by |
|---|---|---|
| R1, R2 | one anchor per publisher, source and recipe; no zero digest | `test_refusesAnAnchorTwiceOrAZeroDigest` |
| R3 | only the operator attests, once per release | `test_onlyTheOperatorAttestsAndOnlyOncePerRelease` |
| R4 | an attestation locks a seat for its window, and never leaves while its digest is challenged | `test_anAttesterLocksASeatForTheWindow`, `test_locksStayWhileChallengedAndCreditLeavesOnlyByPull` |
| R5 | at most 9 attesters per digest | `test_aDigestTakesAtMostNineAttesters`, `invariant_aRefutedDigestLeavesNoAttesterBonded` |
| R6 | a digest counts only when upheld, or with 3 attesters, all windows passed, unchallenged | `test_aDigestCountsWithThreeAttestersOnceEveryWindowPassed`, `test_anUpheldDigestPaysTheStakeToItsAttesters` |
| R7, R8 | a challenge needs an open digest with an attester, pulls fee and stake whole, and no attester judges it | `test_aChallengePullsFeeAndStakeAndNoAttesterJudgesIt`, `test_aChallengeNeedsAnOpenClaimWithAttesters` |
| R9 | a refuted digest slashes every attester and refunds the stake | `test_aRefutedDigestSlashesEveryAttesterAndRefundsTheStake` |
| R10 | an upheld digest pays the stake to its attesters and the fee to the winning jurors | `test_anUpheldDigestPaysTheStakeToItsAttesters` |
| R11 | a failed jury refunds fee and stake and reopens the digest | `test_aFailedJuryRefundsTheChallengeAndReopensTheClaim` |
| R12 | `balanceOf(registry) = totalCredit + held` | `invariant_registryBalanceSheet` |
| R13 | `held` is the fee and stake of the digests under challenge | `invariant_heldIsTheOpenChallenges` |
| R14 | every attester of a refuted digest is slashed | `invariant_aRefutedDigestLeavesNoAttesterBonded` |
| R15 | NOX leaves only by `withdrawCredit`, whole, to a named address | `test_creditIsWithdrawnWhole`, `test_locksStayWhileChallengedAndCreditLeavesOnlyByPull` |
| R16 | the guardian pauses anchors, attestations and challenges, never a lock release, a verdict or a withdrawal; only the timelock unpauses | `test_theGuardianPausesNewWorkButNeverALockRelease` |
| R17 | only the jury reports a verdict, and only for a panel this registry opened | `test_locksStayWhileChallengedAndCreditLeavesOnlyByPull` |

## Running the evidence

| Command | Result |
|---|---|
| `forge test --no-match-path 'test/fork/*'` | 229 tests in 60 suites pass, including the 16 invariant tests |
| `halmos --match-contract SymbolicTest --loop 24 --solver-timeout-assertion 0` | 4 properties pass |
| `halmos --match-contract FeeCapProof --solver bitwuzla --solver-timeout-assertion 0` | `check_theFeeIsAtMostATenthUnderTheCap` passes for every 64-bit amount |
| `python3 tools/fee_cap_proof.py` | unsat at 1000 bps; at 1001 bps z3 finds a counterexample |
| `python3 tools/pull_only.py` | 6 sends, each inside `withdrawCredit` or `claimPool` |

Fuzz tests run 1000 runs; each invariant test runs 256 runs of depth 64
(`foundry.toml`). The results above are from forge 1.8.6, halmos 0.3.3
(with `FOUNDRY_LINT_LINT_ON_BUILD=false`, see the contracts README) and z3
4.12.6.

The fork suite, `NOX_FORK_RPC=<mainnet archive rpc> forge test
--match-path 'test/fork/*'`, forks Ethereum mainnet at block 26,550,773
(`test/fork/ForkFixture.sol`), before the token current implementation
took effect at block 26,574,147. It runs against the implementation in
place at that block, and its tests call `setExemptions`, `setFees` and
`setBlacklist`, which the current implementation does not have
(`cast selectors $(cast code 0x961df76e76c4455fb7580A5E0330F03e4C07d409)`).
