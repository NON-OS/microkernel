# Threat model: modified software, leaks, front-running and griefing

Attacks X6 to X9, by parties already inside the protocol. Assets and
attackers (A1 to A9) are defined in [`THREAT-MODEL.md`](THREAT-MODEL.md).

## X6 A machine attests, then runs modified software (A2)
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

## X7 Hidden-test leak (A1, A3)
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

## X8 Front-running a claim, proof or vote (A1, A3, A4)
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

## X9 Dispute griefing (A1)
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
