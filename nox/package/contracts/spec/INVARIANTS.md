# Invariants

Status: DESIGNED. Each invariant names the test that holds it. Every test is
TO BUILD under `nox/package/contracts/test/invariant/`, run by forge stateful
fuzzer, with handlers that call every external function, including a
handler that warps time.

## Conservation

- **I1 Bond solvency.** `NOX.balanceOf(bond)` = Σ machine bonds + Σ
  credits + unassigned reward dust. Neither side can drift.
- **I2 Settlement solvency.** `NOX.balanceOf(settlement)` = Σ credits +
  Σ open channel balances (`deposited − settled`) + Σ escrowed order prices
  + Σ open bounty pots + Σ unclaimed pool balances + Σ held dispute
  deposits.
- **I3 No mint.** No contract here can raise the NOX total supply, and
  none ever holds more NOX than was transferred in.
- **I4 Pull only.** NOX leaves a contract only through `withdrawCredit`
  (bond, settlement, jury, release registry, proof bounty) or `claimPool`;
  `withdrawBond` pays by way of credit. Each sends at most the caller
  recorded balance, then zeroes it.

## Fees

- **I5 Fee cap.** For every payment, `fee ≤ amount × 1000 / 10000`. The
  treasury, creator and work parts sum exactly to the fee.
- **I6 Fee change.** `feeBps` changes only through a call from the
  timelock address.
- **I7 Pool exhaustion.** For every epoch and pool, Σ claimed ≤ pool
  amount, and no weight holder claims twice.

## Bonds

- **I8 Lock bound.** For every machine, `locked ≤ bond`.
- **I9 Exit.** No withdrawal happens before `exitAt` or while `locked > 0`.
  `exitAt − request time` = 21 days exactly.
- **I10 Slash once.** A machine is slashed at most once. After a slash its
  bond, weight and locks are zero, and its ekHash cannot register again.
- **I11 Draw weight.** The sum in the draw tree equals Σ bonds of machines
  that are active and not exiting, less what they have still warming (I19). The partial sums of every node agree with a
  naive recomputation.
- **I12 One TPM.** No two machines share an ekHash.
- **I19 Warm-up.** Bond that was registered or topped up less than WARMUP
  ago weighs nothing in the draw: the draw weight plus Σ warming equals the
  active bond, an inactive machine has nothing warming, and no warming bond
  waits more than one WARMUP from its last top-up.

## Channels

- **I13 Monotone settle.** `settled(c)` never decreases and never exceeds
  `deposited(c)`. After `closed(c)` neither changes.
- **I14 Voucher authority.** Only a signature by the channel payer moves
  `settled`.

## Juries

- **I15 Five distinct jurors**, none excluded, each with `seatLock` locked
  until resolve.
- **I16 Verdict determinism.** The outcome is a pure function of the
  revealed votes. A revealed vote equals its commit.
- **I20 Kept seats.** When the verdict of a panel is final, or it fails for want
  of reveals, every one of its jurors that did not reveal the final outcome
  loses `min(seatLock, free bond)` and the rest gain it; total bond falls by
  exactly what was taken, and every seat is released.
- **I21 Appeal custody.** the NOX of the jury equals its held deposits plus its
  credit. A verdict reaches its client exactly once, and only when final.

## Guard

- **I17 Guardian powerlessness.** No call by the guardian changes any
  balance, credit, bond or lock. Pausing never blocks `withdrawCredit`,
  `withdrawBond`, `settle`, `close`, `confirm`, `collect`, `lapseBounty`,
  `resolve` or `claimPool`.
- **I18 Caps.** No inflow raises held funds above the cap in force when it
  happens.

## Evidence

Measured (main merged at 6bce09fcf), in an x86_64
container (Intel Xeon @ 2.10GHz), with forge 1.7.1, halmos 0.3.3 and z3
4.12.6. `tools/check.sh` ran the static checks (`named_tests.py`,
`pull_only.py`, `errors_tested.py`, `events_tested.py`, `kinds_parity.py`,
`doc_numbers.py`, `capture_sim.py --check`), the unit, fuzz and invariant
suites, halmos (SymbolicTest, and FeeCapProof with bitwuzla) and
`fee_cap_proof.py`. The fork suite ran with `NOX_FORK_RPC=https://rpc.flashbots.net
forge test --match-path 'test/fork/*'`, against mainnet block 26550773.
Results: 239 unit, fuzz and invariant tests, 5 halmos proofs (the fee
cap in 133 s), the z3 fee-cap proof and 26 fork tests, all passed. Fuzz tests ran 1000 runs; each invariant ran 256 runs
of depth 64 (16,384 calls).

| Invariant | Held by | Kind | Result |
|---|---|---|---|
| I1 Bond solvency | `invariant_bondSolvencyAndLocks`, `invariant_bondSolventUnderForfeits` (with juror forfeits and appeals), `invariant_bondSolventUnderSlashesAndForfeits` (with attester slashes) | invariant fuzz | pass |
| I2 Settlement solvency | `invariant_settlementBalanceSheet` (with escrowed sales contested, judged by random votes and appealed at random; a rejected sale slashes its seller, so later buys of its listings revert, about 600 of 16,384 calls) | invariant fuzz | pass |
| I3 No mint | `invariant_noMint` | invariant fuzz | pass |
| I4 Pull only | `tools/pull_only.py` (every NoxFlow.send under src/ is inside `withdrawCredit` or `claimPool`, and no other transfer, approval or value send exists; 6 sends), `test_withdrawCreditRefusesNothingAndZeroAddress`, `test_aBlacklistedPayoutBlocksOnlyItself` (fork), `test_attack_aPayeeReenteringTheSettlementIsPaidOnce` | static, unit, fork | pass |
| I5 Fee cap | `check_feePartsSumExactlyToTheFee` (halmos, the split), `check_theFeeIsAtMostATenthUnderTheCap` (halmos, the cap), `tools/fee_cap_proof.py` (z3, the cap), `testFuzz_feePartsSumAndStayUnderTheCap`, `test_theFeeNeverExceedsTenPercent` | symbolic, SMT, fuzz, unit | pass; the cap itself proven: `check_theFeeIsAtMostATenthUnderTheCap` (halmos with bitwuzla, every 64-bit amount, over the compiled code) and `tools/fee_cap_proof.py` (z3, every amount, on the integers the checked arithmetic computes) |
| I6 Fee change | `testFuzz_onlyTheTimelockChangesTheFee` (1000 random callers), `invariant_theFeeNeverMovesWithoutTheTimelock`, `invariant_bondParametersNeverMoveWithoutTheTimelock` (16,384 random calls to every settlement and bond function from any sender but the timelock; every one reverted and none moved a parameter), `test_onlyTheTimelockSetsTheSettlementsFees`, `test_theGuardianCannotChangeParametersOrTakeFunds` | fuzz, invariant fuzz, unit | pass |
| I7 Pool exhaustion | `testFuzz_aPoolPaysAtMostItsPotInAnyClaimOrder` (1000 runs of four creators' random fees, claimed in a random order: never above the pot, under one wei per holder left, a second claim refused), `test_creatorsShareTheirPoolByFeesPaidOnceTheEpochEnds`, `test_washBuyingRecoversAtMostAFifthOfTheFee` | fuzz, unit | pass |
| I8 Lock bound | `invariant_bondSolvencyAndLocks`, `invariant_bondSolventUnderForfeits`, `invariant_bondSolventUnderSlashesAndForfeits`, `test_locksNeedFreeBondAnActiveMachineAndALocker` | invariant fuzz, unit | pass |
| I9 Exit | `test_lockedBondCannotLeave`, `test_exitWaitsTwentyOneDaysThenPaysTheOwner`, `test_aBondLeavesTwentyOneDaysAfterExit` (fork) | unit, fork | pass |
| I10 Slash once | `test_aMachineIsSlashedOnceAndItsTpmNeverReturns`, `test_slashVoidsLocksAndLaterUnlocksAreHarmless` | unit | pass |
| I11 Draw weight | `invariant_bondSolvencyAndLocks`, `check_findReturnsTheSlotHoldingTheTarget` (halmos), `testFuzz_findAndPrefixMatchNaive` | invariant fuzz, symbolic, fuzz | pass |
| I12 One TPM | `test_oneTpmIsOneMachine` | unit | pass |
| I13 Monotone settle | `invariant_channelsNeverOverSettle`, `test_settlePaysTheDifferenceAndSkipsStaleVouchers` | invariant fuzz, unit | pass |
| I14 Voucher authority | `test_refusesAVoucherAboveTheDepositOrNotByThePayer`, `test_payPerUseThroughTheMetersVoucher` (fork) | unit, fork | pass |
| I15 Five distinct jurors | `testFuzz_aPanelIsFiveDistinctLockedJurorsNotTheSeller` (1000 draw seeds), `test_theSellerNeverSitsOnItsOwnJury` | fuzz, unit | pass |
| I16 Verdict determinism | `testFuzz_theVerdictIsTheMajorityAndRepeats` (1000 seeds and vote sets, each drawn and judged twice), `test_tooFewRevealsRedrawsOnceThenFailsAndRefunds` | fuzz, unit | pass |
| I17 Guardian powerlessness | `test_theGuardianMovesNothing`, `test_pauseStopsInflowsButNeverExits` | unit | pass |
| I18 Caps | `test_heldFundsNeverPassTheCap`, `test_refusesASmallBondAndOneOverTheCap` | unit | pass |
| I20 Kept seats | `test_theMinorityForfeitsItsSeatsToTheMajority`, `test_tooFewRevealsChargesTheSilentAndRedraws`, `test_aReversalRefundsTheAppellantAndChargesTheFirstMajority`, `test_aForfeitTakesWarmingBondFirst`, `test_aSlashedJurorGivesNothing`, `testFuzz_anAppealEndsFinalSolventAndUnlocked` | unit, fuzz | pass |
| I21 Appeal custody | `invariant_juryHoldsItsDepositsAndCredit` (random proof bounties judged and, at random, appealed with their own random votes, the handler its own appellant), `invariant_juryHoldsItsDepositsAndCreditUnderAppeals` (the same over random release challenges), `testFuzz_anAppealEndsFinalSolventAndUnlocked` (1000 vote sets on both panels), `test_theClientHearsTheVerdictOnlyAfterTheWindow`, `test_anAppealReversesAVerdictOnTheLiveToken` (fork) | invariant fuzz, fuzz, unit, fork | pass |
| I19 Warm-up | `invariant_warmingBondIsNeverDrawn`, `invariant_bondSolvencyAndLocks`, `test_newBondWeighsInTheDrawOnlyAfterItsWarmUp`, `test_anExitTakesOutWarmAndWarmingBondAlike`, `test_registersAMachineFromItsQuote` | invariant fuzz, unit | pass |

The four symbolic properties this page once listed as to build are proven
by halmos: the magic of the quote parser (`check_quoteRefusesAnyOtherMagic`;
its other refusals are fuzzed and unit tested in `QuoteParser.t.sol`), the
fee split, the Fenwick search over up to 8 leaves, and the equivocation
predicate (`check_equivocationIsExactlyOneSlotTwoBodies`).
