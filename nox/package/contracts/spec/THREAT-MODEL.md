# Threat model

Status: BUILT for every attack below, each with its tests.
This page is written from the side of the attacker. Each attack says who makes
it, what they try, what stops it, the test that shows it stopped, and what
is left over. Nothing here claims a property that a test has not shown;
where nothing stops an attack, the page says so.

## Assets

- NOX held by the contracts: bonds, escrow, channels, bounties, pools,
  jury deposits and credits.
- The integrity of a bond: a slash or forfeit follows proven lying or a
  seat not kept, and nothing else.
- The secrecy of a bounty tests until judging.
- The fairness of a jury draw and of its verdict.

## Attackers

| | Attacker | Can |
|---|---|---|
| A1 | Buyer, poster, challenger, appellant | any calls, any amounts, many addresses |
| A2 | Seller machine | a registered TPM; may run modified software after attesting |
| A3 | Juror machines | drawn by chance; may collude or take bribes |
| A4 | Block proposer | orders transactions; may withhold a block |
| A5 | Registrar | admits EK/AK leaves to an enrolment root |
| A6 | Token Safe (3/5) | sets NOX fees and blacklist, pauses or upgrades the token |
| A7 | Timelock holders | publish and revoke releases, accept roots, set fee and caps after a delay |
| A8 | Guardian | pauses inflows |
| A9 | Capital | flash loans, borrowed or short-held NOX |

## Attacks

Each test named below is in `test/`; `forge test --match-test <name>`
runs it. INVARIANTS.md has the invariant tests.

**X1 Sybil farm: many fake machines** (A2, A5).
- Try: register software TPMs, or one TPM many times, to win draws or farm
  pools.
- Stops it: a quote must be signed by an AK whose EK/AK leaf is in an
  enrolment root the timelock accepted; one EK is one machine forever, even
  after a slash; each machine locks at least `minBond`, so N machines cost
  N × `minBond` of NOX locked 21 days past exit.
- Tests: `test_refusesAnUnenrolledKey`, `test_oneTpmIsOneMachine`,
  `test_aMachineIsSlashedOnceAndItsTpmNeverReturns`,
  `test_refusesASmallBondAndOneOverTheCap`,
  `test_washBuyingRecoversAtMostAFifthOfTheFee`.
- Left over: a dishonest or careless registrar (A5) admits fake leaves. Its
  transcript is public; slashing a registrar is DESIGNED, not built.
  Draw weight is by bond, not by machine count, so splitting one bond over
  many machines buys no extra odds.

**X2 Quote replay or forgery** (A1, A2).
- Try: replay the quote of another machine, reuse an old one, change the image or
  operator, or forge the P-256 signature.
- Stops it: the nonce of the quote binds the address of the bond, the machine, the
  operator, a recent block and the hash of that block; the digest must be a live
  release; the signature is checked by the P256VERIFY precompile (EIP-7951,
  0x100). There is no software fallback: where the precompile is missing
  the call answers empty, which reads as a bad signature, so a valid quote
  fails closed rather than an invalid one passing.
- Tests: `test_refusesAStaleQuote`, `test_refusesAQuoteOfAnotherImage`,
  `test_refusesAQuoteSignedByAnotherKey`,
  `test_refusesAQuoteForAnotherOperator`, `test_refusesARevokedRelease`,
  `testFuzz_p256AcceptsOnlyTheSignedDigest`,
  `test_attack_withoutThePrecompileEveryQuoteIsRefused` (run as prague),
  `test_attack_withThePrecompileTheSameQuotePasses`,
  `check_quoteRefusesAnyOtherMagic` (halmos).
- Left over: a quote proves the boot state at quote time only (X5).

**X3 Flash-loan or just-in-time bond** (A9, A3).
- Try: borrow NOX, bond it just before a draw to win seats, and repay in the
  same transaction or soon after.
- Stops it: new bond warms for 7 days before it weighs in the draw (I19),
  and bond that has entered leaves only 21 days after `requestExit`, so a
  loan cannot be repaid from it.
- Tests: `testFuzz_attack_aFlashBondIsNeverDrawn` (a machine holding 95% of
  all bond, 1000 seeds, never drawn), `test_attack_aTopUpJustBeforeTheDrawAddsNoOdds`,
  `test_attack_aFlashBondCannotLeaveForTwentyOneDays`,
  `test_newBondWeighsInTheDrawOnlyAfterItsWarmUp`,
  `invariant_warmingBondIsNeverDrawn`.
- Left over: capital held for 7 days does buy odds in proportion to its share
  of warmed bond; that is the design (X4).

**X4 Jury capture: bias, bribery, collusion** (A3, A4).
- Try: hold or bribe 3 of 5 seats and vote a false verdict; copy another
  the vote of the juror; skip revealing to stall.
- Stops it:
  - seats are drawn by warmed bond weight from a seed fixed 5 blocks ahead;
  - votes are commit-reveal, each commit bound to its juror;
  - a juror that does not reveal, or reveals other than the final verdict,
    forfeits its seat lock to those who kept theirs (I20);
  - anyone may appeal within 2 days by depositing 5 seat locks; five fresh
    jurors, none from the first panel, give a final verdict, and the first
    panel is charged against it (I21).
- Tests: `testFuzz_aPanelIsFiveDistinctLockedJurorsNotTheSeller`,
  `testFuzz_theVerdictIsTheMajorityAndRepeats`,
  `test_votesStayHiddenUntilTheCommitWindowCloses`,
  `test_theMinorityForfeitsItsSeatsToTheMajority`,
  `test_tooFewRevealsChargesTheSilentAndRedraws`,
  `test_aReversalRefundsTheAppellantAndChargesTheFirstMajority`,
  `testFuzz_anAppealEndsFinalSolventAndUnlocked`.
- Left over: an attacker holding enough warmed bond to win 3 seats on both
  panels wins. With share p of warmed bond, the chance of 3 or more of 5
  seats on one panel is about Σ C(5,k) p^k (1−p)^(5−k) for k ≥ 3 (0.16 at
  p = 0.3, 0.5 at p = 0.5), and both panels must fall. ECONOMICS prices
  this. A bribe paid off chain is not visible; the forfeit and appeal make
  a bribed false vote cost the seat lock when an appeal reverses it.

**X5 Draw-seed grinding** (A4, A1).
- Try: a proposer withholds the seed block; a caller waits for a hash it
  likes.
- Stops it: the seed block is fixed when the panel opens, and no draw runs
  before it exists. Past 256 blocks its hash is gone, and the draw moves to
  a block not yet made instead of using any later hash.
- Tests: `test_attack_nobodyDrawsBeforeTheSeedBlockExists`,
  `test_attack_waitingOutTheSeedMovesTheDrawForward`,
  `testFuzz_attack_noCallerOrMomentChangesTheSeats` (any caller, any block
  the seed is readable at, any clock: the same five),
  `test_attack_bondAddedAfterTheSeedChangesNoSeat` (bond added once the
  seed is known is still warming, so it weighs nothing in the draw).
- Left over: a proposer may withhold the seed block at the price of its
  block reward, one re-roll per block withheld. The bound: an attacker
  holding a fraction f of the warmed draw weight seats three of five with
  probability p(f) = sum over k = 3..5 of C(5, k) f^k (1 - f)^(5 - k) per
  roll, so a captured panel costs about one block reward divided by p(f)
  in forgone rewards, and only to proposers who are due the seed block.
  What a captured first panel can take is the subject escrow or bounty
  reward plus the losers' seat locks; it is not final, because anyone may
  appeal and the appeal panel excludes all five first jurors, so the
  attacker must win a second, independent draw as well. The Vyper jury
  (`nox/vyper/src/jury_draw.vy`) has the same exposure. Later fixes: a
  beacon-root seed (EIP-4788), a seed committed and revealed by the drawn
  machines themselves, or a verifiable random function; each is a new
  deployment, since the deployed contracts cannot change.

**X6 Machine attests, then runs modified software** (A2).
- Try: register honestly, then sell results from altered software.
- Stops it: anything it signs that does not reproduce can be challenged; a
  lost jury takes the whole bond, half to the prover; two signed bodies for
  one slot are slashable by anyone.
- Tests: `test_aScoreThatDoesNotReproduceCostsTheBond`,
  `test_aRejectedDeliveryRefundsTheBuyerAndSlashesTheSeller`,
  `test_equivocationSlashesTheWholeBondHalfToTheProver`,
  `check_equivocationIsExactlyOneSlotTwoBodies` (halmos),
  `test_anExitingMachineIsStillSlashable`.
- Left over: work nobody disputes is not checked. `registerBound` publishes
  the capsule registry root and DMA posture; v1 records an unconfined
  posture and does not refuse it.

**X7 Hidden-test leak** (A1, A3).
- Try: read the tests of a bounty before claims close and fit a solution; or
  read them after judging and reuse the benchmark of a poster; or, as the poster,
  withhold or garble the key to keep the reward.
- Stops it:
  - a settlement bounty keeps only `vaultCommit` on chain until claims
    close, and its vault must be the one committed;
  - a sealed-tests proof bounty never publishes the key: the poster wraps it
    to the X25519 key of each drawn juror, per panel, and only those five can
    open the tests;
  - a poster who does not seal, or whose wraps the jury cannot open (bit 7),
    loses the reward to the revealed claimants.
- Tests: `test_theVaultOpensOnlyAfterClaimsClose`,
  `test_theVaultMustBeTheOneCommitted`, `test_anUnopenedVaultLapsesToTheClaimants`,
  `test_aSealGoesOnceToTheDrawnPanelFromThePoster`,
  `test_anUnsealedPanelPaysTheRevealedClaimants`,
  `test_aSealTheJuryCannotOpenPaysTheRevealedClaimants`,
  `test_anAppealPanelIsSealedLikeTheFirst`,
  `test_aSealedBountyIsPaidWholeOnTheLiveToken` (fork); the wrap itself in
  `userland/nonos_nox_chunks/tests/vault_wrap.rs` (opens for its juror and
  panel only; any changed byte refuses).
- Left over: a juror can leak the tests it was sealed, and nothing on chain
  shows it. The key of a settlement bounty is public once its vault opens, by
  design, so anyone can audit that jury.

**X8 Front-running a claim, proof or vote** (A1, A3, A4).
- Try: copy a pending claim, proof or vote from the mempool.
- Stops it: proof claims and votes are commit-reveal; each commit hashes the
  committing machine, so a copied commit never reveals for another machine.
  Bounty claims are signed statements of the claiming machine, one per
  machine, closed at the deadline; the earliest passing claim wins.
- Tests: `test_aRevealMustMatchItsOwnCommitInTheWindow`,
  `test_aCommitLocksASeatAndIsTheOperatorsOnce`,
  `test_theEarliestRevealedPassingProofWins`,
  `test_claimsCloseAtTheDeadlineAndOnePerMachine`,
  `test_theEarliestPassingClaimWins`.
- Left over: after the vault opens, solutions are public by design.

X9 to X15, the attacks on funds, liveness and governance, are in
[THREAT-MODEL-FUNDS.md](THREAT-MODEL-FUNDS.md), with the same layout.

## Out of scope

- Confidentiality of inputs against the operator of a seller with physical
  access.
- RPC linkability; see `userland/capsule_nox_settle/README.md`.
