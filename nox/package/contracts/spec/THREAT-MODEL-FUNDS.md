# Threat model: held funds

Attacks X10 to X15 on the funds the contracts hold. Assets and attackers (A1 to A9) are defined in [`THREAT-MODEL.md`](THREAT-MODEL.md).

## X10 Mass attestation of a release (A2, A3)
- Try: many machines attest a digest that does not reproduce.
- Stops it: at most 9 attesters, 3 needed, each locking a seat for 7 days;
  one challenge before a jury that excludes them slashes every attester.
- Tests: `test_aDigestTakesAtMostNineAttesters`,
  `test_aDigestCountsWithThreeAttestersOnceEveryWindowPassed`,
  `test_aRefutedDigestSlashesEveryAttesterAndRefundsTheStake`,
  `invariant_aRefutedDigestLeavesNoAttesterBonded`,
  `test_aRefutedDigestPaysTheChallengerOnTheLiveToken`.
- Left: if no one challenges within the window, the digest counts.

## X11 Reentrancy (A1)
- Try: re-enter a withdrawal from inside its own transfer.
- Stops it: state changes precede every transfer. The bond, settlement,
  registry and proof bounty mark every entry that moves NOX `nonReentrant`;
  NoxJury has no guard, and its `withdrawCredit` zeroes the credit before
  sending.
- Tests: `test_attack_aPayeeReenteringTheSettlementIsPaidOnce`,
  `test_attack_aPayeeReenteringTheBondIsPaidOnce`,
  `test_attack_anAppellantReenteringTheJuryIsPaidOnce`,
  `test_attack_aChallengerReenteringTheRegistryIsPaidOnce`,
  `test_attack_aPosterReenteringTheProofBountyIsPaidOnce`, each with a
  test token that calls the recipient back mid-transfer.

## X12 Rounding, short transfers, zero amounts (A1, A6)
- Try: profit from rounding; pay a contract less than it records.
- Stops it: fee parts sum exactly to the fee and division remainders go to
  the treasury; every pull compares the balance before and after and
  reverts `FeeCharged` if less arrived; `NoxFlow` refuses a zero pull or
  send with `ZeroAmount`.
- Tests: `check_feePartsSumExactlyToTheFee`,
  `testFuzz_feePartsSumAndStayUnderTheCap`,
  `test_aPullThatArrivesShortIsRefused`,
  `test_aTransferFeeIsRefusedUntilTheContractIsExempt`,
  `test_theTokenRefusesZeroAndAFreeSaleSendsNone`,
  `test_aChannelOfZeroIsRefused`, `test_aTopUpOfZeroIsRefused`,
  `test_aBondTopUpOfZeroIsRefused`, `test_aBountyOfZeroIsRefused`,
  `test_theFlowItselfMovesNoZero`.

## X13 Stuck funds and unbounded loops (A1)
- Try: block others' payouts with an address that cannot receive; lock
  funds forever; make a call run out of gas.
- Stops it: payouts are pulled to any address the creditor names, so a
  recipient that cannot receive blocks only itself; every held amount has a
  timed exit (lapse, close, collect, refund, withdraw); loops are bounded
  by 8 claims, 5 jurors, 64 draw tries, 9 exclusions at open, 9 attesters
  and a draw tree of depth 20.
- Tests: `test_aBlacklistedPayoutBlocksOnlyItself`,
  `test_creditOfABlacklistedAccountLeavesToAnotherAddress`,
  `test_closeReturnsTheRestAfterExpiryAndGrace`,
  `test_anUnopenedVaultLapsesToTheClaimants`,
  `test_atMostEightClaimsAndNoneAfterTheDeadline`,
  `test_attack_anOverlongExclusionIsRefused`,
  `test_attack_onlyTheSettlementOrAClientOpensAPanel`,
  `test_creditSentToTheZeroAddressStays`.
- Left: the jury `withdrawCredit` does not check for address zero and
  relies on the token refusing that transfer. `settle` takes a
  caller-sized array whose gas only the caller pays.

## X14 Governance abuse (A7, A8)
- Try: change fees or caps at once; unpause or move funds as the
  guardian; revoke a release to trap bonds.
- Stops it: parameters change only from the immutable timelock address;
  the fee is capped at 10% in code; the guardian can only pause inflows
  and revoke releases, and only the timelock unpauses (I17); a revoked
  release makes machines ineligible and moves no funds.
- Tests: `test_theGuardianMovesNothing`,
  `test_theGuardianCannotChangeParametersOrTakeFunds`,
  `test_pauseStopsInflowsButNeverExits`,
  `test_theGuardianPausesNewWorkButNeverALockRelease`,
  `test_theFeeNeverExceedsTenPercent`,
  `test_pauseStopsRegistrationOnlyTheTimelockLiftsIt`.
- Left: the delay lives in the timelock contract, not here; the deploy
  script checks it only at deployment. An accepted bad enrolment root
  admits fake machines.

## X15 Token-level action (A6)
- At implementation `0x961df76e76c4455fb7580A5E0330F03e4C07d409`, active
  since block 26,574,147, $NOX has no upgrade, blacklist, pause or mint
  function, and its Safe can only lower the 0% buy and 3% sell tax on the
  listed pair. A tax on a transfer into one of these contracts would make
  that call revert (`FeeCharged`) rather than under-record it (X12).
- The fork tests that blacklist an address through the Safe
  (`test_theSafeCanFreezeTheSettlementAndNothingHereStopsIt`,
  `test_aBlacklistedPayoutBlocksOnlyItself`) run at block 26,550,773,
  before that implementation ([INVARIANTS.md](INVARIANTS.md)).
