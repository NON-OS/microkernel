# Threat model

Written from the side of the attacker. Each attack names who makes it, what it
tries, what in the code stops it, the tests that show it, and what is left.
Each test is under `test/`; `forge test --match-test <name>` runs it, and
`tools/named_tests.py` fails if a test named here does not exist.

## Assets

- NOX held by the contracts: bonds, escrow, channels, bounties, pools,
  dispute and appeal deposits, credit.
- The integrity of a bond: a slash or forfeit follows proven lying or a
  seat not kept, and nothing else.
- The secrecy of a bounty tests until judging.
- The fairness of a jury draw and its verdict.

## Attackers

| Id | Attacker | Can |
|---|---|---|
| A1 | Buyer, poster, challenger, appellant | any call, any amount, many addresses |
| A2 | Seller machine | a registered TPM; may run modified software after attesting |
| A3 | Juror machines | drawn by chance; may collude or take bribes |
| A4 | Block proposer | orders transactions; may withhold a block |
| A5 | Builder of an enrolment root | admits EK and AK leaves |
| A6 | Token Safe | at implementation `0x961df76e76c4455fb7580A5E0330F03e4C07d409`, only lowers the 0% buy and 3% sell tax on the listed pair |
| A7 | Timelock | publishes and revokes releases, accepts roots, sets fees, minimum bond and caps, unpauses |
| A8 | Guardian | pauses inflows, revokes releases |
| A9 | Capital | flash loans, borrowed or briefly held NOX |

## Attacks

### X1 Sybil machines (A2, A5)
- Try: register software TPMs, or one TPM many times, to win draws or
  farm pools.
- Stops it: a quote must be signed by an AK whose EK and AK leaf is under a
  root the timelock accepted; one EK is one machine forever; each machine
  locks at least `minBond`. Draw weight follows bond, not machine count.
- Tests: `test_refusesAnUnenrolledKey`, `test_oneTpmIsOneMachine`,
  `test_aMachineIsSlashedOnceAndItsTpmNeverReturns`,
  `test_refusesASmallBondAndOneOverTheCap`,
  `test_washBuyingRecoversAtMostAFifthOfTheFee`.
- Left: a root builder that admits fake leaves is caught only by auditing
  how the root was built. No contract here slashes a root builder.

### X2 Quote replay or forgery (A1, A2)
- Try: replay the quote of another machine, reuse an old one, change the image
  or operator, or forge the signature.
- Stops it: the nonce binds chain, bond, machine, operator, a recent block
  and its hash; the PCRs must give a live release; P256VERIFY checks the
  signature, and without the precompile every quote is refused.
- Tests: `test_refusesAStaleQuote`, `test_refusesAQuoteOfAnotherImage`,
  `test_refusesAQuoteSignedByAnotherKey`,
  `test_refusesAQuoteForAnotherOperator`, `test_refusesARevokedRelease`,
  `testFuzz_p256AcceptsOnlyTheSignedDigest`,
  `test_attack_withoutThePrecompileEveryQuoteIsRefused`,
  `test_attack_withThePrecompileTheSameQuotePasses`,
  `check_quoteRefusesAnyOtherMagic`.
- Left: a quote proves the boot state at quote time only (X6).

### X3 Flash-loan or just-in-time bond (A9, A3)
- Try: bond borrowed NOX just before a draw to win seats.
- Stops it: new bond has no draw weight for 7 days (I19), and bond leaves
  only 21 days after `requestExit`.
- Tests: `testFuzz_attack_aFlashBondIsNeverDrawn`,
  `test_attack_aTopUpJustBeforeTheDrawAddsNoOdds`,
  `test_attack_aFlashBondCannotLeaveForTwentyOneDays`,
  `test_newBondWeighsInTheDrawOnlyAfterItsWarmUp`,
  `invariant_warmingBondIsNeverDrawn`.
- Left: bond held for 7 days buys draw odds in proportion to its share of
  warmed bond (X4).

### X4 Jury capture (A3, A4)
- Try: hold or bribe 3 of 5 seats; copy the vote of another juror; withhold a
  reveal to stall.
- Stops it: seats are drawn by warmed bond from a seed fixed 5 blocks
  ahead; votes are commit-reveal, each commit bound to its juror; a juror
  that does not reveal, or reveals other than the final verdict, forfeits
  its seat (I20); anyone may appeal within 2 days, and five other jurors
  give a final verdict against which the first panel is charged (I21).
- Tests: `testFuzz_aPanelIsFiveDistinctLockedJurorsNotTheSeller`,
  `testFuzz_theVerdictIsTheMajorityAndRepeats`,
  `test_votesStayHiddenUntilTheCommitWindowCloses`,
  `test_theMinorityForfeitsItsSeatsToTheMajority`,
  `test_tooFewRevealsChargesTheSilentAndRedraws`,
  `test_aReversalRefundsTheAppellantAndChargesTheFirstMajority`,
  `testFuzz_anAppealEndsFinalSolventAndUnlocked`.
- Also (J2): a draw weight counts at most 6 `minBond` and only while the
  machine could take a seat, so each counted weight lies in `[minBond, 6
  minBond]`; new jury work needs 25 machines with weight. One machine then
  holds at most 1/5 of the draw, and at most 37.5% of what is left to a
  panel that excluded 14 of 25, one seat of five. Release liveness is
  checked at draw time, like exclusions.
- Left: an attacker with enough machines with draw weight to win 3 seats
  on both panels wins. [ECONOMICS.md](ECONOMICS.md) gives the odds. A bribe paid off chain
  is not visible.

### X5 Draw-seed grinding (A4, A1)
- Try: withhold the seed block, or wait for a hash the caller likes.
- Stops it: the seed block is fixed when the panel opens, and no draw runs
  before it exists. Once its hash is unreadable, the draw moves to a block
  not yet made.
- Tests: `test_attack_nobodyDrawsBeforeTheSeedBlockExists`,
  `test_attack_waitingOutTheSeedMovesTheDrawForward`,
  `testFuzz_attack_noCallerOrMomentChangesTheSeats`,
  `test_attack_bondAddedAfterTheSeedChangesNoSeat`.
- Left: the proposer of the seed block may withhold it at the cost of its
  block reward, one re-roll per withheld block. With a fraction f of warmed
  weight, one roll seats three of five with probability
  `sum over k = 3..5 of C(5, k) f^k (1 - f)^(5 - k)`. A captured first
  panel is still open to appeal to a panel that excludes all five.

### X6 A machine attests, then runs modified software (A2)
- Try: register honestly, then sell results from altered software.
- Stops it: anything it signs can be challenged, and a lost jury takes the
  whole bond, half to the prover; two signed bodies for one slot are
  slashable by anyone.
- Tests: `test_aScoreThatDoesNotReproduceCostsTheBond`,
  `test_aRejectedDeliveryRefundsTheBuyerAndSlashesTheSeller`,
  `test_equivocationSlashesTheWholeBondHalfToTheProver`,
  `check_equivocationIsExactlyOneSlotTwoBodies`,
  `test_anExitingMachineIsStillSlashable`.
- Left: work nobody disputes is not checked. `registerBound` records the
  DMA posture and does not refuse an unconfined one.

### X7 Hidden-test leak (A1, A3)
- Try: read the tests of a bounty before claims close; or, as the poster,
  withhold or garble the key to keep the reward.
- Stops it: a settlement bounty keeps only `vaultCommit` on chain until
  claims close, and its vault must match it; a sealed-tests proof bounty
  never publishes the key, only wraps to each drawn juror; a poster that
  does not seal, or whose wraps the jurors cannot open, loses the reward to
  the revealed claimants.
- Tests: `test_theVaultOpensOnlyAfterClaimsClose`,
  `test_theVaultMustBeTheOneCommitted`,
  `test_anUnopenedVaultLapsesToTheClaimants`,
  `test_aSealGoesOnceToTheDrawnPanelFromThePoster`,
  `test_anUnsealedPanelPaysTheRevealedClaimants`,
  `test_aSealTheJuryCannotOpenPaysTheRevealedClaimants`,
  `test_anAppealPanelIsSealedLikeTheFirst`.
- Left: a juror can leak the tests it was sealed. A settlement bounty
  key is public once its vault opens.

### X8 Front-running a claim, proof or vote (A1, A3, A4)
- Try: copy a pending claim, proof or vote from the mempool.
- Stops it: proof claims and votes are commit-reveal and each commit hashes
  the committing machine; settlement claims are Statements signed by the
  claiming machine, one per machine, and the earliest passing claim wins.
- Tests: `test_aRevealMustMatchItsOwnCommitInTheWindow`,
  `test_aCommitLocksASeatAndIsTheOperatorsOnce`,
  `test_theEarliestRevealedPassingProofWins`,
  `test_claimsCloseAtTheDeadlineAndOnePerMachine`,
  `test_theEarliestPassingClaimWins`.
- Left: after a settlement vault opens, solutions are public.

### X9 Dispute griefing (A1)
- Try: contest every sale, challenge every score or release, appeal every
  verdict, to delay payment.
- Stops it: every dispute pulls the jury fee whole, a challenge also a
  stake, an appeal 5 seat locks, and the losing side pays. Delay is bounded
  by one redraw and one appeal.
- Tests: `test_aPostPullsTheRewardAndTheJuryFeeWhole`,
  `test_aChallengePullsFeeAndStakeAndNoAttesterJudgesIt`,
  `test_anUpheldVerdictPaysTheDepositToTheSecondMajority`,
  `test_aFailedPanelIsNotAppealable`.
- Left: a griefer willing to lose its deposits delays one payout by one
  redraw and one appeal.

The attacks on held funds, X10 to X15, are in [`THREAT-MODEL-FUNDS.md`](THREAT-MODEL-FUNDS.md).

## Out of scope

- The $NOX token and its Safe.
- The OS-side capsules (`capsule_payment`, `capsule_nox_settle`) and the
  off-chain checks behind an enrolment root.
- Confidentiality of a seller inputs against its own operator.
- RPC linkability (`userland/capsule_nox_settle/README.md`).
