# Threat model: funds, liveness and governance

The attacks X9 to X15 of [THREAT-MODEL.md](THREAT-MODEL.md), which names the
assets and the attackers (A1 to A9) they refer to. Each attack says who makes
it, what they try, what stops it, the test that shows it stopped, and what is
left over. Each test named is in `test/`; `forge test --match-test <name>`
runs it.

## Attacks

**X9 Dispute griefing** (A1).
- Try: contest every sale, challenge every score or release, appeal every
  verdict, to delay payment.
- Stops it: every dispute pulls `juryFee` whole; a challenge also pulls a
  stake; an appeal pulls 5 seat locks; the loser pays. Delay is bounded:
  one redraw, one appeal.
- Tests: `test_aPostPullsTheRewardAndTheJuryFeeWhole`,
  `test_aChallengePullsFeeAndStakeAndNoAttesterJudgesIt`,
  `test_anUpheldVerdictPaysTheDepositToTheSecondMajority`,
  `test_aFailedPanelIsNotAppealable`.
- Left over: a griefer willing to lose the fee and deposit delays one
  payout by one redraw and one appeal: about 14 days in all.

**X10 Release-registry mass attestation** (A2, A3).
- Try: many machines attest a release digest that does not reproduce, so
  it counts as reproduced.
- Stops it: at most 9 attesters per digest, 3 needed, each locking a seat
  for the window; one challenge with a jury that excludes them, and a
  refuted digest slashes every attester and refunds the stake.
- Tests: `test_aDigestTakesAtMostNineAttesters`,
  `test_aDigestCountsWithThreeAttestersOnceEveryWindowPassed`,
  `test_aRefutedDigestSlashesEveryAttesterAndRefundsTheStake`,
  `invariant_aRefutedDigestLeavesNoAttesterBonded`,
  `test_aRefutedDigestPaysTheChallengerOnTheLiveToken` (fork).
- Left over: if no one challenges within the window, the digest counts.

**X11 Reentrancy** (A1, hostile token).
- Try: re-enter a withdrawal from inside its own transfer.
- Stops it: NOX makes no recipient callback; every state change precedes the
  transfer and every external entry that moves NOX is `nonReentrant` (the
  jury `withdrawCredit` zeroes the credit first). A test token that does
  call the recipient back mid-transfer still pays once.
- Tests: `test_attack_aPayeeReenteringTheSettlementIsPaidOnce`,
  `test_attack_aPayeeReenteringTheBondIsPaidOnce`,
  `test_attack_anAppellantReenteringTheJuryIsPaidOnce`,
  `test_attack_aChallengerReenteringTheRegistryIsPaidOnce`,
  `test_attack_aPosterReenteringTheProofBountyIsPaidOnce`. The last three
  give the contract more NOX than it owes first, so a second payment could
  not fail for want of funds; each fails if its contract pays before it
  zeroes the credit.

**X12 Rounding, fee-on-transfer, zero transfers** (A1, A6).
- Try: profit from rounding; pay a contract less than it records.
- Stops it: fee parts sum exactly to the fee (proved by halmos), dust goes
  to the treasury; every pull checks the amount that arrived; no path sends
  zero: NoxFlow refuses a zero pull or send with `ZeroAmount` before the
  token is called, so a zero channel, top-up, bond top-up or bounty is
  refused by name and not by the token.
- Tests: `check_feePartsSumExactlyToTheFee` (halmos),
  `testFuzz_feePartsSumAndStayUnderTheCap`, `test_aPullThatArrivesShortIsRefused`,
  `test_aTransferFeeIsRefusedUntilTheContractIsExempt` (fork),
  `test_theTokenRefusesZeroAndAFreeSaleSendsNone`,
  `test_aChannelOfZeroIsRefused`, `test_aTopUpOfZeroIsRefused`,
  `test_aBondTopUpOfZeroIsRefused`, `test_aBountyOfZeroIsRefused`,
  `test_theFlowItselfMovesNoZero`.

**X13 Blacklist, stuck funds and unbounded loops** (A1, A6).
- Try: block others' payouts with a blacklisted address; lock funds
  forever; make a call run out of gas.
- Stops it: payouts are pull-only to any address, so a blacklisted
  recipient blocks only itself; every held amount has a timed exit (lapse,
  close, refund, withdraw); every loop is bounded: 8 claims, 5 jurors, 64
  draw tries, 9 exclusions, 9 attesters, a Fenwick depth of 20.
- Tests: `test_aBlacklistedPayoutBlocksOnlyItself` (fork),
  `test_creditOfABlacklistedAccountLeavesToAnotherAddress`,
  `test_closeReturnsTheRestAfterExpiryAndGrace`,
  `test_anUnopenedVaultLapsesToTheClaimants`,
  `test_atMostEightClaimsAndNoneAfterTheDeadline`,
  `test_attack_anOverlongExclusionIsRefused`,
  `test_attack_onlyTheSettlementOrAClientOpensAPanel`,
  `test_creditSentToTheZeroAddressStays`.
- A withdrawal to address 0 is refused: four contracts check it, and the
  jury, which does not, relies on the token refusing the transfer (the
  live token does, `test_anAppealReversesAVerdictOnTheLiveToken`); either
  way the credit stays. A token upgrade that allowed it (X15) would burn
  the credit of only the caller.
- Left over: `settle` takes a caller-sized array; only that caller pays for
  it, and the meter keeps it under SETTLE_GAS_MAX.

**X14 Governance capture, timelock bypass, guardian abuse** (A6, A7, A8).
- Try: change fees or caps at once; unpause or move funds as the guardian;
  revoke a release to trap bonds.
- Stops it: parameters change only from `timelock`, an immutable address;
  the fee is capped at 10% in code; the guardian can only pause inflows,
  never exits, and only the timelock unpauses (I17); revoking a release
  makes machines inactive and moves no funds.
- Tests: `test_theGuardianMovesNothing`,
  `test_theGuardianCannotChangeParametersOrTakeFunds`,
  `test_pauseStopsInflowsButNeverExits`,
  `test_theGuardianPausesNewWorkButNeverALockRelease`,
  `test_theFeeNeverExceedsTenPercent`,
  `test_pauseStopsRegistrationOnlyTheTimelockLiftsIt`.
- Left over: the delay lives in the timelock contract the deployer deploys,
  not in these contracts; the deploy script must check it. Accepting a bad
  enrolment root admits fake machines; GOVERNANCE limits who can.

**X15 Token-level freeze** (A6).
- Try: the token Safe blacklists or pauses a contract, or upgrades NOX.
- Stops it: nothing here can.
- Tests: `test_theSafeCanFreezeTheSettlementAndNothingHereStopsIt` (fork)
  shows it.
- Left over: buyers and sellers must be told.
