# NoxProofBounty

Status: EXISTS, tested on the host (`test/unit/ProofClaims.t.sol`,
`test/unit/ProofJudging.t.sol`, `test/invariant/ProofInvariants.t.sol`).
Not deployed anywhere.

A bounty on a Lean theorem statement. It pays the earliest committed proof
that passes the deterministic check, re-checked by a jury of bonded
machines running `lake build` and `check_axioms` on the sealed statement.
The reward pays only for a proof that checks: proof of useful work.

## Flow

1. **Post.** A poster names `statement`, the hash of a sealed statement
   bundle (the Lean file of the statement, the `lean-toolchain` line, the axiom
   list a proof may use), with the reward, a commit deadline and a reveal
   deadline at least `MIN_REVEAL` (1 day) later. The reward and the jury
   fee in force are pulled whole. The id is `keccak256(abi.encode(
   PROOF_BOUNTY_TAG, chainId, contract, poster, nonce))`.
2. **Commit.** Before the commit deadline, a bonded machine operator
   commits `keccak256(abi.encode(PROOF_COMMIT_TAG, bountyId, machineId,
   proofHash, salt))`. That locks `bond.seatLock()` until the bounty
   closes. At most `MAX_CLAIMS` (8): the jury votes one bit per claim and
   counts eight.
3. **Reveal.** Between the deadlines, the operator reveals `proofHash` and
   `salt`; they must open its own commitment. The files of the proof are served
   off chain by that hash. A proof seen in the open after another reveal
   cannot be claimed: every commitment was made before any reveal, and each
   binds its machine.
4. **Judge.** Anyone, after the reveal deadline. With no proof revealed,
   reward and fee return to the poster. Otherwise a jury (subject kind 5)
   of five bonded machines, none of them a claimant, runs the check on every
   revealed proof: bit i is claim i proof passing.
5. **Verdict.** The earliest revealed claim whose bit is set wins the
   reward. The jurors who voted with the outcome share the fee. With no
   passing proof the reward returns to the poster; a jury that fails returns
   reward and fee. The lock of every claim is released. Division remainders go
   to the treasury.

## Sealed tests

A bounty posted with `postSealed(vaultCommit, …)` hides its tests from
everyone but the jurors drawn to judge it, and keeps them hidden after.
`vaultCommit` is `Ids.vault(bountyId, vaultHash, vaultKey)`: the tests are
encrypted under `vaultKey` and served off chain by `vaultHash`.

1. **Seal keys.** the operator of a machine publishes an X25519 key with
   `setSealKey`. A juror without one cannot be sealed to.
2. **Claims** are committed and revealed as above; at most 7, because vote
   bit 7 (`SEAL_FAILED_BIT`) is kept for the seal.
3. **Seal.** After `judge` opens the jury and the panel is drawn, the poster
   posts five wraps with `seal(bountyId, panelId, wraps)` before the panel
   commit window closes: wrap i is the vault key wrapped to juror i seal
   key, exactly `WRAP_LEN` (80) bytes, or empty for a juror with no key.
   Once per panel. An appeal panel is sealed the same way with its own id.
   The wrap is eph_pk[32] | ChaCha20-Poly1305 over the vault key, keyed by
   keccak256(`NONOS.nox.vault.wrap.v1` | X25519 shared | eph_pk | juror_pk),
   nonce zero, with bountyId | panelId as associated data
   (`userland/nonos_nox_chunks/src/vault_wrap.rs`). The vault key is never
   published on chain.
4. **Vote.** Each juror opens its wrap, decrypts the tests and runs them on
   every revealed claim: bit i is claim i passing. A juror whose wrap does
   not open votes bit 7.
5. **The poster default.** If the first panel was never sealed, or the
   final verdict sets bit 7, the reward is split equally among the revealed
   claimants (remainder to the treasury), never returned to the poster. A
   jury that fails on an unsealed bounty does the same, with the jury fee
   to the treasury. Otherwise the verdict pays as above.

The contract cannot read a wrap. A poster who seals garbage is caught by
the jurors' bit 7; a juror who leaks the tests it was sealed is not caught
by anything on chain (THREAT-MODEL X7).

## Invariants

| # | Invariant | Test | Result |
|---|---|---|---|
| P1 | A post pulls reward and jury fee whole | `test_aPostPullsTheRewardAndTheJuryFeeWhole` | pass |
| P2 | A post needs a future commit deadline, a reveal window of at least a day and a reward | `test_refusesBadWindowsAndAZeroReward` | pass |
| P3 | A commit is that of the operator, once per machine per bounty, and locks a seat | `test_aCommitLocksASeatAndIsTheOperatorsOnce` | pass |
| P4 | At most 8 claims, none after the commit deadline | `test_atMostEightClaimsAndNoneAfterTheDeadline` | pass |
| P5 | A reveal opens its own commitment, inside the reveal window, once | `test_aRevealMustMatchItsOwnCommitInTheWindow` | pass |
| P6 | A proof revealed by one claimant cannot be revealed by another | `test_aRevealMustMatchItsOwnCommitInTheWindow` | pass |
| P7 | No judging before the reveal deadline, and once only | `test_noJudgingBeforeTheRevealWindowEnds`, `test_onlyTheJuryReportsAndOnlyOnceJudging` | pass |
| P8 | No revealed proof returns reward and fee to the poster | `test_noRevealedProofReturnsEverythingToThePoster` | pass |
| P9 | The earliest revealed passing proof wins; an unrevealed claim never does | `test_theEarliestRevealedPassingProofWins` | pass |
| P10 | No claimant sits on the jury | `test_theEarliestRevealedPassingProofWins` | pass |
| P11 | No passing proof returns the reward; the majority jurors are paid | `test_noPassingProofReturnsTheRewardAndPaysTheJury` | pass |
| P12 | A failed jury returns reward and fee | `test_aFailedJuryReturnsRewardAndFee` | pass |
| P13 | Only the jury reports a verdict; NOX leaves only by `withdrawCredit`, whole | `test_onlyTheJuryReportsAndOnlyOnceJudging`, `test_theWinnerWithdrawsWhole` | pass |
| P14 | `balanceOf(bounties) = totalCredit + held` | `invariant_proofBalanceSheet` | pass |
| P15 | `held` is the reward and fee of every bounty not closed | `invariant_heldAndLocksAreTheOpenBounties` | pass |
| P16 | Every bond lock it holds is a claim on a bounty not closed | `invariant_heldAndLocksAreTheOpenBounties` | pass |
| P17 | The guardian pauses posts and commits, never a reveal, a judgement or a withdrawal | `test_theGuardianPausesPostsAndCommitsButNeverAReveal` | pass |
| P18 | the operator of Only a machine sets its seal key | `test_onlyItsOperatorSetsASealKey` | pass |
| P19 | Only the poster seals, once per panel, only a drawn panel of its bounty, each wrap 80 bytes or empty for a keyless juror | `test_aSealGoesOnceToTheDrawnPanelFromThePoster`, `test_aWrapIsTheEightyBytesUserlandMakes` | pass |
| P20 | No seal once the commit window of the panel has closed; no seal on a public bounty | `test_noSealAfterThePanelsCommitWindow`, `test_aPublicBountyIsNeverSealed` | pass |
| P21 | A sealed bounty pays the earliest passing claim, like a public one | `test_aSealedBountyPaysTheEarliestPassingClaim` | pass |
| P22 | An unsealed panel, or a verdict with bit 7, pays the revealed claimants, never the poster | `test_anUnsealedPanelPaysTheRevealedClaimants`, `test_aSealTheJuryCannotOpenPaysTheRevealedClaimants` | pass |
| P23 | A sealed bounty takes at most 7 claims | `test_aSealedBountyTakesAtMostSevenClaims` | pass |
| P24 | A jury that fails on an unsealed bounty pays the claimants, and the fee to the treasury | `test_aFailedJuryOnAnUnsealedBountyPaysTheClaimantsNotThePoster` | pass |
| P25 | An appeal panel is sealed with its own id, and its verdict is final | `test_anAppealPanelIsSealedLikeTheFirst` | pass |

P14 to P16 ran 256 runs of depth 64 (16,384 random calls): public and
sealed-tests posts (the sealed ones never sealed, so their verdicts take
the default path), commits and reveals by 14 machines, judgements with
random votes and absences, withdrawals and time.

## Interface, events and errors

`src/interfaces/INoxProofBounty.sol`; ABI `nox/package/abi/NoxProofBounty.json`,
storage layout `nox/package/layout/NoxProofBounty.json`.

Events: `Posted`, `Committed`, `Revealed`, `Judging`, `Won`, `Unmet`
(reason 1 no proof revealed, 2 none passed, 3 jury failed), `Defaulted`,
`SealKeySet`, `Sealed`, `Credited`, `CreditWithdrawn`, `JuryFeeSet`,
`Paused`, `Unpaused`.

Errors: `BadWindows`, `ZeroReward`, `WrongState`, `TooEarly`, `TooLate`,
`TooManyClaims`, `AlreadyClaimed`, `NotOperator`, `NotClaimant`,
`CommitMismatch`, `AlreadyRevealed`, `NotJury`, `UnknownJury`,
`NothingToWithdraw`, `NotPoster`, `NotSealedTests`, `NotItsPanel`,
`AlreadySealed`, `BadWrap`, and `Guarded`.

## Deployment, upgrade and pause

A client of the bond and the jury (abi/NOX_WORK_V1_2.md), deployed after the
registry: bond, settlement, jury, registry, proof bounty. Constructor:
`(nox, bond, jury, treasury, timelock, guardian, juryFee)`. Immutable; the
timelock sets the jury fee for later posts and lifts a pause. It must be
fee exempt on NOX.

## What it does not do

- The check runs off chain on the jurors' machines. A verdict rests on
  three of five randomly drawn, bond-weighted machines (THREAT-MODEL T4).
- It pays the earliest passing proof, not the shortest or the fastest.
- A claimant whose proof fails is not slashed: a proof that does not check
  is no lie, and its seat lock is released like the others.
