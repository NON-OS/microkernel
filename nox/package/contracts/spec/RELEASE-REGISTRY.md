# NoxReleaseRegistry

Status: EXISTS, tested on the host (`test/unit/RegistryAnchors.t.sol`,
`test/unit/RegistryChallenges.t.sol`, `test/invariant/RegistryInvariants.t.sol`).
Not deployed anywhere.

Release digests anchored on chain, and bonded machines attesting that they
rebuilt a release reproducibly to a digest. An attester whose digest a
jury finds does not reproduce is slashed.

## Flow

1. **Anchor.** Anyone publishes `(sourceHash, recipeDigest, digest)`. The
   anchor id is `keccak256(abi.encode(ANCHOR_TAG, chainId, registry,
   publisher, sourceHash, recipeDigest))`, so one publisher anchors one
   source and recipe once. The digest is the claim of the publisher; it counts
   for nothing until machines attest it.
2. **Attest.** A bonded, the operator of active machine attests the digest its
   own rebuild gave. That locks `bond.seatLock()` (one jury seat, a tenth
   of the minimum bond) for `WINDOW` (7 days). A machine attests a release
   once. A digest takes at most `MAX_ATTESTERS` (9) attesters, because the
   jury must be able to exclude all of them.
3. **Count.** `reproduced(anchorId, digest)` is true once a jury upheld the
   digest, or once `QUORUM` (3) machines attested it and every one of
   their windows passed with no challenge open.
4. **Challenge.** Anyone challenges an open digest with at least one
   attester, paying `juryFee + stake`, pulled whole (a token fee on the
   pull reverts). The jury (subject kind 4) draws five bonded machines,
   none of them an attester of the digest, who rebuild the release from
   the anchored source and recipe. Bit 0 of the verdict is "reproduces".
5. **Verdict.**
   - *Upheld*: the stake is split among the attesters' owners; the fee
     among the jurors who voted with the outcome.
   - *Refuted*: the stake returns to the challenger, every attester is
     slashed through `bond.slashFor` (half its bond to the challenger, half
     to every other active bond), and the fee goes to the majority jurors.
     A digest once refuted takes no further attestations.
   - *Failed jury* (fewer than three reveals twice): fee and stake return
     to the challenger, and the digest is open again.
   Division remainders go to the treasury.
6. **Release.** Once its window has passed and its digest is not under
   challenge, anyone releases the lock of an attester.

## Invariants

| # | Invariant | Test | Result |
|---|---|---|---|
| R1 | A release is anchored once per publisher, source and recipe | `test_refusesAnAnchorTwiceOrAZeroDigest` | pass |
| R2 | No anchor or attestation names a zero digest | `test_refusesAnAnchorTwiceOrAZeroDigest` | pass |
| R3 | the operator of Only a machine attests for it, once per release | `test_onlyTheOperatorAttestsAndOnlyOncePerRelease` | pass |
| R4 | An attestation locks seatLock until its window ends, and never leaves while its digest is challenged | `test_anAttesterLocksASeatForTheWindow`, `test_locksStayWhileChallengedAndCreditLeavesOnlyByPull` | pass |
| R5 | A digest has at most 9 attesters | `test_aDigestTakesAtMostNineAttesters`, `invariant_aRefutedDigestLeavesNoAttesterBonded` | pass |
| R6 | A digest counts only when upheld, or with 3 attesters, all windows passed, unchallenged | `test_aDigestCountsWithThreeAttestersOnceEveryWindowPassed`, `test_anUpheldDigestPaysTheStakeToItsAttesters` | pass |
| R7 | A challenge needs an open digest with an attester, and pulls fee and stake whole | `test_aChallengePullsFeeAndStakeAndNoAttesterJudgesIt`, `test_aChallengeNeedsAnOpenClaimWithAttesters` | pass |
| R8 | No attester sits on the jury of its own digest | `test_aChallengePullsFeeAndStakeAndNoAttesterJudgesIt` | pass |
| R9 | A refuted digest slashes every attester, half each bond to the challenger, and refunds the stake | `test_aRefutedDigestSlashesEveryAttesterAndRefundsTheStake` | pass |
| R10 | An upheld digest pays the stake to its attesters and the fee to the majority jurors | `test_anUpheldDigestPaysTheStakeToItsAttesters` | pass |
| R11 | A failed jury refunds fee and stake and reopens the digest | `test_aFailedJuryRefundsTheChallengeAndReopensTheClaim` | pass |
| R12 | `balanceOf(registry) = totalCredit + held` | `invariant_registryBalanceSheet` | pass |
| R13 | `held` is exactly the fee and stake of the digests under challenge | `invariant_heldIsTheOpenChallenges` | pass |
| R14 | Every attester of a refuted digest is slashed | `invariant_aRefutedDigestLeavesNoAttesterBonded` | pass |
| R15 | NOX leaves only by `withdrawCredit`, whole, to a named address | `test_creditIsWithdrawnWhole`, `test_locksStayWhileChallengedAndCreditLeavesOnlyByPull` | pass |
| R16 | The guardian pauses anchors, attestations and challenges, never a lock release, a verdict or a withdrawal; only the timelock unpauses | `test_theGuardianPausesNewWorkButNeverALockRelease` | pass |
| R17 | Only the jury reports a verdict, and only for a panel this registry opened | `test_locksStayWhileChallengedAndCreditLeavesOnlyByPull` | pass |

The invariants R12 to R14 ran 256 runs of depth 64 (16,384 random calls):
attestations by 14 machines, challenges, juries with random votes and
absences, lock releases, withdrawals and time.

## Interface, events and errors

`src/interfaces/INoxReleaseRegistry.sol`; the ABI is
`nox/package/abi/NoxReleaseRegistry.json` and the storage layout
`nox/package/layout/NoxReleaseRegistry.json`, both generated by
`tools/export.py`.

Events: `Anchored`, `Attested`, `LockReleased`, `Challenged`, `Upheld`,
`Refuted`, `ChallengeFailed`, `AttesterSlashed`, `AttesterGone` (an
attester already slashed elsewhere, named rather than allowed to stop the
verdict), `Credited`, `CreditWithdrawn`, `FeesSet`, and `Guarded`
`Paused` and `Unpaused`.

Errors: `UnknownAnchor`, `AlreadyAnchored`, `ZeroDigest`, `NotOperator`,
`AlreadyAttested`, `NotAttested`, `AlreadyReleased`, `TooManyAttesters`,
`WrongClaimState`, `NoAttesters`, `StillLocked`, `NotJury`, `UnknownJury`,
`NothingToWithdraw`, and `Guarded` `NotTimelock`, `NotGuardian`,
`IsPaused`, `ZeroAddress`. The bond `NotActive` and
`InsufficientFreeBond` surface through `attest`; `NoxFlow` `FeeCharged`
through `challenge`.

## Deployment, upgrade and pause

The registry is a client of the bond and the jury (abi/NOX_WORK_V1_2.md).
Both are built with its address before it exists, and it refuses to
deploy unless both name it: deploy the bond, the settlement, the jury and
then the registry, each at the address the bond was given.

Constructor: `(nox, bond, jury, treasury, timelock, guardian, juryFee,
stake)`. There is no proxy and no upgrade path: the code is immutable. The
timelock changes `juryFee` and `stake` and lifts a pause. The guardian only
pauses new anchors, attestations and challenges.

## What it does not do

- The jurors rebuild off chain; the contract trusts the majority of five
  bond-weighted, randomly drawn machines (THREAT-MODEL T4). Capturing a
  verdict needs three of five seats.
- The registry must be fee exempt on NOX, like the settlement and the bond:
  a fee on the challenge pull reverts it.
