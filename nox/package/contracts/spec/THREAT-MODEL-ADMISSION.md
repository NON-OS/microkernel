# Threat model: machines, bonds and the jury draw

Attacks X1 to X5, on who gets a bond and a jury seat. Assets and attackers
(A1 to A9) are defined in [`THREAT-MODEL.md`](THREAT-MODEL.md).

## X1 Sybil machines (A2, A5)
- Try: register software TPMs, or one TPM many times, to win draws or
  farm pools.
- Stops it: one EK is one machine forever; each machine locks at least
  `minBond`. Draw weight follows bond, not machine count.
- Tests: `test_oneTpmIsOneMachine`,
  `test_aMachineIsSlashedOnceAndItsTpmNeverReturns`,
  `test_refusesASmallBondAndOneOverTheCap`,
  `test_washBuyingRecoversAtMostAFifthOfTheFee`.
- Left: registration takes no enrolment proof, so a software TPM can
  register. Whether a TPM is genuine is challenged later by a separate
  contract, outside this reference.

## X2 Quote replay or forgery (A1, A2)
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

## X3 Flash-loan or just-in-time bond (A9, A3)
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

## X4 Jury capture (A3, A4)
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

## X5 Draw-seed grinding (A4, A1)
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
