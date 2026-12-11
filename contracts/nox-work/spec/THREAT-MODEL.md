# Threat model

Status: DESIGNED. This page lists who can attack, what each attacker can do,
and what the design does about it. Wherever the design does not stop an
attack, it says so. Nothing here claims a property that a test or an audit
has not established.

## Assets

- NOX held in the two contracts: bonds, escrow, channels, bounties, pools
  and credits.
- The integrity of a bond: a slash must follow proven lying, and nothing
  else.
- The secrecy of a bounty tests until judging.
- The fairness of a jury draw.

## Actors

| Actor | Capability |
|---|---|
| A1 Buyer, poster, challenger | any calls, any amounts, many addresses |
| A2 Seller machine | a registered TPM; may run modified software after attesting |
| A3 Juror machine | drawn by chance; may collude with others |
| A4 Block proposer | orders transactions; may withhold a block |
| A5 Registrar | admits leaves to an enrolment root |
| A6 Token Safe (3/5) | sets NOX fees and blacklist, pauses the token, can upgrade the implementation of the token |
| A7 Timelock holders | publish and revoke releases, accept roots, set the fee and caps after a delay |
| A8 Guardian | pauses inflows |

## Threats and responses

**T1 Software TPM registers** (A2, A5).
- The quote check alone does not stop it.
- The enrolment root is what stops it: the registrar checks the EK chain and
  activates the credential.
- **Residual risk:** a dishonest or careless registrar. Its transcript is
  public and anyone can audit it. Slashing a registrar is DESIGNED, not
  built.

**T2 Machine attests, then runs modified software** (A2).
- A quote proves the boot state at quote time only.
- The response is economic. Anything the machine signs that does not
  reproduce can be challenged, and a lost jury takes the whole bond.
- What it cannot catch: work no one disputes.
- A machine registered through `registerBound` has its capsule registry
  root and DMA posture signed into the quote and published.
  `unconfinedGrants > 0`, or an IOMMU not enforcing, means device DMA
  could reach the kernel after the quote. Version 1 records this and does
  not refuse it; requiring an enforcing IOMMU is a governance choice that
  would shut out machines without one.

**T3 Equivocation and replayed statements** (A2).
- Statements are EIP-712 under the domain of the bond, so they bind the chain and
  the contract.
- Two different bodies for one (kind, subject, seq) are slashable by anyone.

**T4 Jury capture** (A3).
- An attacker needs 3 of the 5 seats. The draw is weighted by bond, so their
  odds rise with the fraction of total bond they hold.
- Seats lock `seatLock`. A minority juror is not slashed in v1; they only
  lose the fee.
- **Residual risk:** an attacker with a large share of the bond.
  ECONOMICS shows the cost per fraction of capture.

**T5 Draw bias** (A4).
- The seed is the hash of a block fixed DRAW_DELAY blocks in advance. The
  proposer of that block can withhold it and lose the block reward. That
  gives one re-roll per withheld block.
- Accepted for v1 and documented.
- A beacon-based seed (EIP-4788 roots) is a candidate for v2.

**T6 Copying jury votes** (A3).
- Commit-reveal stops it.
- A juror who never reveals is not counted. Fewer than 3 reveals causes one
  redraw.

**T7 Bounty test leakage** (A1).
- Only `vaultCommit` is on chain until the poster opens the vault. The
  ciphertext is distributed off chain under that commitment.
- After judging, the key is public, and so are the tests. That is intended:
  it lets anyone audit the jury.
- **Residual risk:** a poster who never opens the vault. lapseBounty pays the
  claimants instead.

**T8 Wash trading for pools** (A1, A2).
- The creator pool is weighted by fees paid, and is 20% of fees.
- A farm that pays fee `f` gets back at most `0.2f`.
- The work pool is weighted only by jury seats on the winning side.

**T9 Fee-on-transfer and zero transfers** (token).
- Every pull checks the received amount, and no code path transfers zero.
- The contracts require fee exemption, and the fork tests run against the
  real bytecode.

**T10 Token-level freeze** (A6).
- The Safe can blacklist or pause either contract, or upgrade NOX itself.
  Any of these freezes or changes every balance.
- The contracts cannot prevent it.
- Buyers and sellers must be told (LEGAL-QUESTIONS C2).

**T11 Payout blocking** (A1).
- Payouts are pull-only and name any destination. A blacklisted recipient
  blocks only itself.

**T12 Reentrancy** (all).
- NOX is the only token, and it makes no recipient callback.
- Every state change happens before the transfer, and every external entry
  is nonReentrant.

**T13 Timelock abuse** (A7).
- Changes wait for the delay.
- The fee is capped at 10% in code.
- Revoking a release only makes machines inactive; it moves no funds.
- Accepting a bad enrolment root admits fake machines. That is the largest
  governance power, and GOVERNANCE limits it.

**T14 Guardian abuse** (A8).
- The guardian can only stop inflows (I17). Pause and unpause are
  asymmetric: only the timelock can unpause.

**T15 Griefing with disputes** (A1).
- Every dispute costs `juryFee`, and a challenge also costs `stake`. The
  loser pays.

**T16 Gas exhaustion** (all).
- Every loop is bounded: at most 8 claims, 5 jurors, 64 draw tries, and a
  Fenwick depth of 20.
- `settle` takes a caller-sized array. The meter bounds it under
  SETTLE_GAS_MAX.

## Out of scope

- Confidentiality of inputs against the operator of a seller (physical access).
- RPC linkability; see `userland/capsule_nox_settle/README.md`.
- Front-running of public bounty solutions after the vault opens. Claims are
  sealed by their deadline, so the vault opens only after it.
