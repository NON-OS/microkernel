# Specification

What each operation of NoxMachineBond, NoxWorkSettlement and NoxJury does,
in the order the code checks and changes state. NoxReleaseRegistry and
NoxProofBounty are in [RELEASE-REGISTRY.md](RELEASE-REGISTRY.md) and
[PROOF-BOUNTY.md](PROOF-BOUNTY.md); registration quotes and releases are in
[TPM-QUOTE.md](TPM-QUOTE.md). The wire formats (ids, Statements, Vouchers)
are in `abi/NOX_WORK_V1.md` and `abi/NOX_WORK_V1_2.md` at the repository
root; `src/lib/Ids.sol` derives every id.

## Parameters

| Name | Value | Where | Changed by |
|---|---|---|---|
| `EXIT_DELAY` | 21 days | `bond/BondState.sol` | constant |
| `WARMUP` | 7 days | `bond/BondState.sol` | constant |
| `GRACE` | 1 day after channel expiry | `settlement/SettleState.sol` | constant |
| `EPOCH` | 7 days, counted from deployment (`genesis`) | `settlement/SettleState.sol` | constant |
| `DELIVERY_WINDOW` | 3 days | `settlement/SettleState.sol` | constant |
| `MAX_CLAIMS` | 8 per settlement bounty | `settlement/SettleState.sol` | constant |
| `MAX_FEE_BPS` | 1000 | `lib/FeeSplit.sol` | constant |
| `SIZE`, `MAJORITY` | 5 jurors, 3 votes | `jury/JuryState.sol` | constant |
| `MAX_TRIES`, `MAX_EXCLUDE` | 64 draw tries, 9 exclusions at open | `jury/JuryState.sol` | constant |
| `DRAW_DELAY` | 5 blocks | `jury/JuryState.sol` | constant |
| `COMMIT_WINDOW`, `REVEAL_WINDOW`, `APPEAL_WINDOW` | 2 days each | `jury/JuryState.sol` | constant |
| `APPEAL_SEATS` | 5 seat locks per appeal | `jury/JuryState.sol` | constant |
| `DrawTree.DEPTH` | 20, so at most 2^20 machine slots | `lib/DrawTree.sol` | constant |
| `minBond` | set at deployment, never 0 | bond | timelock |
| `cap` (bond) | ceiling on `totalBonded` | bond | timelock |
| `feeBps` | set at deployment, at most 1000 | settlement | timelock |
| `juryFee` (settlement) | set at deployment | settlement | timelock |
| `cap` (settlement) | ceiling on `held` | settlement | timelock |
| `seatLock()` | `minBond / 10` | bond | follows `minBond` |

Who may call the timelock and guardian functions is in
[GOVERNANCE.md](GOVERNANCE.md).

## NoxMachineBond

A machine is keyed by `machineId = keccak256(MACHINE_TAG, ekHash)`. Its
status is one of None, Active, Exiting, Closed or Slashed. `isActive` is
true only for an Active machine whose current release is published and not
revoked; only such a machine can take a lock.

### register and registerBound

Paused: refused. Anyone may send the call and pays the bond.
1. `operator` and `owner` are not zero.
2. `machineId` has status None, so a TPM that registered once, whatever
   happened since, is refused (`AlreadyRegistered`).
3. The enrolment leaf of `(ekHash, akX, akY)` proves, by OpenZeppelin
   sorted-pair Merkle proof, to a root the timelock accepted.
4. `amount >= minBond` and `totalBonded + amount <= cap`.
5. `refBlock` is below the current block and its hash is readable (the
   last 256 blocks).
6. The release is published and not revoked; the quote parses; its
   `extraData` equals the expected value; its PCR selection and digest
   give the release id; the P-256 signature by `(akX, akY)` over
   `sha256(quoteInfo)` verifies ([TPM-QUOTE.md](TPM-QUOTE.md)).
7. The machine is stored as Active with attestation 0, the bond starts
   warming, and `amount` is pulled from the caller and must arrive whole.

`register` expects `extraData` to be the quote nonce; `registerBound`
expects the BLAKE3 fold of the nonce with the posture it is given, and
emits `PostureAttested`. The posture is recorded, not judged.

### reattest and reattestBound

Paused: refused. Only the operator, only for an Active machine. The quote
is checked as above under the stored attestation key. A new attestation
number is appended (`attestedRelease(machineId, n)`) and becomes the
current release, so a machine whose release was revoked becomes eligible
again by re-attesting to a live one.

### Bond size, warm-up and exit

- `topUpBond`: paused: refused. Anyone, for an Active machine, within the
  cap. The amount joins the slash-share base at once and starts warming;
  every top-up restarts the wait for all of the machine warming bond
  (`warmAt = now + WARMUP`).
- `warm`: anyone, for an Active machine, once `now >= warmAt`, moves all
  of its warming bond into the draw tree. Before then it reverts
  `NotWarm(warmAt)`, and with nothing warming `NothingWarming`.
- `requestExit`: the owner, for an Active machine. The machine draw
  weight and warming bond leave the draw and the slash-share base, its
  status becomes Exiting and `exitAt = now + EXIT_DELAY`. It can take no
  new lock and stays slashable.
- `withdrawBond`: the owner, once Exiting, `now >= exitAt` and nothing is
  locked. The bond is credited to the owner and the machine becomes Closed.
- `withdrawCredit(to)`: sends the whole credit of the caller to `to`, which must
  not be zero.

None of `warm`, `requestExit`, `withdrawBond`, `claimRewards` or
`withdrawCredit` can be paused.

### Locks

`lock` and `unlock` are callable by the settlement, the jury and the
clients fixed at construction (the release registry and the proof bounty).
`lock` needs an eligible machine with `bond - locked >= amount`. `unlock`
of a slashed machine does nothing, since the slash voided its locks.

### Slash

The whole bond is taken: half, rounded down, is credited to the prover;
the rest is spread over every active bond through `accRewardPerBond`, or
credited to the treasury when no active bond remains. Locks are zeroed,
the status becomes Slashed, and the machine id can never register again.
Active and Exiting machines are slashable; others revert `NothingToSlash`.

- `proveEquivocation(a, sigA, b, sigB)`: anyone. Both Statements are signed
  by the operator of the machine (EIP-712 domain "NONOS Bond", version 1) and
  share machine, kind, subject and seq with different bodies.
- `proveContradiction(s, sig)`: anyone. A signed Statement names an
  attestation number the machine never made, or a release that attestation
  did not prove.
- `slashFor(machineId, prover)`: the settlement, the jury or a client,
  after a jury rules against the machine.

A machine share of slashes and forfeits is moved into its owner credit
on every change to its bond and by `claimRewards`. An Exiting machine earns
no further share.

### forfeit

Only the jury. For each losing juror it takes up to the seat lock from
free bond, warming bond first, then draw weight. A Slashed, Closed or
fully locked machine gives nothing, and the call never reverts on one.
The total is credited in equal shares to the winning addresses; the
remainder, or all of it with no winners, is spread over active bond.

### Releases and enrolment roots

`publishRelease` (timelock) sets `releases[keccak256(IMAGE_TAG,
pcrSelectHash, pcrDigest)]` to published and not revoked; publishing a
revoked release again restores it. `revokeRelease` (timelock or guardian)
marks a published release revoked and moves no funds. `setEnrolRoot`
(timelock) accepts or withdraws a root.

## NoxWorkSettlement

Every NOX the settlement holds is in one of three counters: `held`
(escrow, channels, bounties, dispute deposits), `pooled` (unclaimed epoch
pools) or `totalCredit`. Every inflow raises `held` and is refused above
`cap`. Paused: `list`, `buy`, `buyEscrowed`, `contest`, `challengeScore`,
`open`, `topUp`, `post` and `claimBounty` are refused; nothing else is.

### Fees and pools

A settled amount pays `fee = amount * feeBps / 10000`, split by
`lib/FeeSplit.sol`: `fee / 10` to the credit of the treasury, `fee * 2 / 10` to
the epoch creator pool, and the rest to its work pool. The payee is
credited `amount - fee`. For sales and channel payments the payout address
gains `fee` of creator weight; bounty rewards add no creator weight. Each
juror paid from a jury fee gains one unit of work weight.

`claimPool(pool, epoch, to)` (pool 1 work, 2 creator) pays, once per
account and only after the epoch ends, `pot * weight / totalWeight`
directly to `to`. An epoch pool with no weight cannot be claimed.

A jury fee is split equally among the winning jurors' owners, remainder to
the treasury; with no winners it all goes to the treasury.

### Listings

- `list(listing, statement, sig)`: `listingId = keccak256(LISTING_TAG,
  chainid, settlement, machineId, contentHash, salt)` must be new; the
  price model is 0 to 3 (free, paid, per use, escrowed), the kind 1 to 4,
  the payout not zero, and `stake >= seatLock`. The Statement must be a
  LISTING with `subject = listingId` and `body = keccak256(abi.encode(listing))`,
  from an eligible machine, naming its current release and newest
  attestation, signed by its operator. The stake is locked in the bond.
- `delist`: the operator. The stake is unlocked once no escrowed order or
  score challenge on the listing is open.

A listing whose machine is not eligible cannot be bought or opened against.

### Purchases

- `buy(listingId, maxPrice)` (paid): `price <= maxPrice`; the price is
  pulled and settled at once. `Purchased` carries the `orderId`.
- `buyEscrowed` (escrowed): the price is pulled and held for
  `DELIVERY_WINDOW`. Then exactly one of:
  - the buyer calls `confirm`, which pays out as `buy` does;
  - anyone calls `collect` after the window, which pays out the same way;
  - the buyer calls `contest` within the window and pays `juryFee`, which
    opens a jury (subject kind 2) excluding the machine of the seller.
- Verdict on a contest, bit 0 meaning the delivery holds:
  - holds: the jury fee pays the jurors and the order pays out;
  - does not hold: the jury fee pays the jurors, the price is refunded,
    and the seller is slashed with the buyer as prover;
  - jury failed: the price and the jury fee are refunded to the buyer.

### Score challenges

`challengeScore(listingId)`: anyone, for an active listing with a non-zero
`claimHash`. The challenger deposits `juryFee + stake` (the listing
stake), and a jury (subject kind 3) excluding the seller machine judges
bit 0, "the score reproduces".
- holds: the jury fee pays the jurors, the stake part is credited to the
  payout;
- does not hold: the jury fee pays the jurors, the stake part returns to
  the challenger, the machine is slashed with the challenger as prover,
  and the listing is delisted;
- jury failed: the whole deposit returns to the challenger.

The jury id derives from the subject, and NoxJury refuses a second panel
for the same subject, so a listing can be challenged once and an order
contested once.

### Channels

- `open(payee, listingId, amount, expiry, reclaimTo)`: `payee` and
  `reclaimTo` not zero, `expiry > now + GRACE`; if `listingId` names a
  listing it must be usable and per use, and `payee` its payout. The id
  uses `openNonce[payer]++`. The amount is pulled.
- `topUp`: anyone, before expiry, on an open channel.
- `settle(vouchers, sigs)`: anyone, never paused. Each Voucher must be
  signed by the payer of the channel (EIP-712 domain "NONOS Settlement",
  version 1), match the channel payer, payee, listing and expiry, carry
  the unit of the listing when there is a listing, and have `cumulative <=
  deposited`, before `expiry + GRACE`. A voucher at or below `settled` is
  skipped; any other fault reverts the batch. `paid = cumulative - settled`
  is settled to the payee with the fee.
- `close`: anyone, from `expiry + GRACE`; `deposited - settled` is credited
  to `reclaimTo`.

### Bounties

- `post(vaultCommit, reward, claimEnd, revealEnd)`: `claimEnd > now`,
  `revealEnd >= claimEnd + 1 day`, `reward > 0`. The jury fee and the claim
  lock (`seatLock`) in force are fixed on the bounty; `reward + juryFee` is
  pulled.
- `claimBounty(bountyId, statement, sig)`: before `claimEnd`, at most 8
  claims, one per machine, each a CLAIM Statement with `subject =
  bountyId` from an eligible machine. The claim lock is locked.
- `openVault(bountyId, vaultHash, vaultKey)`: the poster, from `claimEnd`
  until `revealEnd`. `keccak256(VAULT_TAG, bountyId, vaultHash, vaultKey)`
  must equal `vaultCommit`. `VaultOpened` publishes the key. With no claims
  the poster is refunded; otherwise a jury (subject kind 1) excluding every
  claimant judges one bit per claim.
- Verdict: the jury fee pays the jurors and the earliest claim whose bit is
  set wins `reward - fee`, credited to the owner of its machine. With no bit
  set, the reward returns to the poster. A failed jury returns reward and
  jury fee to the poster. Claim locks are released in every case.
- `lapseBounty`: anyone, from `revealEnd`, while the vault is unopened.
  `reward + juryFee` is split equally among the claimants' owners, the
  remainder to the first; with no claims it returns to the poster.

## NoxJury

NoxJury has no owner, timelock, guardian, pause or settable parameter. Only
the settlement and the clients fixed at construction open panels, and each
is told its panels' verdicts through `onVerdict`. Its only NOX is appeal
deposits and the credit they become.

### open and draw

- `open(subjectKind, subjectId, exclude)`: at most 9 exclusions; `juryId =
  keccak256(JURY_TAG, chainid, jury, subjectKind, subjectId, 0)` must be
  new; `drawBlock = block.number + DRAW_DELAY`.
- `draw`: anyone, once `block.number > drawBlock`. If the hash of that block is
  no longer readable, `drawBlock` moves to `block.number + DRAW_DELAY` and
  nothing else happens. Otherwise the seat is `seatLock()` and, for up to
  64 tries, `keccak256(seed, t) % drawWeight` picks a machine by warmed
  bond weight, where `seed = keccak256(blockhash, juryId, round)`; an
  excluded, already seated, ineligible or under-bonded machine is skipped,
  and the seat of each seated juror is locked. With fewer than 5 seated, the
  seats are released and the panel fails at once.

### Votes

`commitVote` before `commitEnd` (2 days after the draw) and `revealVote`
until `revealEnd` (2 days later), each sent by the operator of the juror. The
commit is `keccak256(juryId, machineId, vote, salt)` and the reveal must
open it.

### resolve

Anyone, after `revealEnd` or once all five revealed.
- Fewer than 3 reveals: the seats are released and every juror that did
  not reveal forfeits its seat. Round 0 reopens as round 1 with a new draw
  block; any other round fails and its client is told at once.
- Otherwise bit i of the 8-bit outcome is set when at least 3 reveals set
  it. The winners are the owners of jurors whose revealed vote equals the
  outcome. The verdict of a first panel waits `APPEAL_WINDOW` with its seats
  still locked; `finalize`, callable by anyone after that, settles the
  seats against the verdict and tells the client.

When a verdict is final, or a panel fails for want of reveals, every juror
of the panel that did not reveal, or revealed other than the final
outcome, forfeits up to its seat lock from free bond through
`NoxMachineBond.forfeit`, and the jurors that kept their seats share it.

### appeal

Anyone, once per first panel, before its `appealEnd`. The appellant
deposits `APPEAL_SEATS * seatLock()`. An appeal panel (round 2) is opened
for the same subject, excluding the first panel exclusions and its five
jurors; it is drawn and voted as any panel and never redrawn. Its verdict
is final:
- upheld: the deposit is credited in equal shares to the appeal panel
  winners, remainder to the first of them, or to the appellant when there
  is no winner;
- reversed: the deposit is credited back to the appellant, and the
  client is told the appeal outcome and winners;
- appeal panel failed: the deposit is credited back and the first verdict
  stands.

The seats of the first panel are then settled against the final verdict, so a
reversal charges the first majority. `withdrawCredit(to)` pays the
the jury credit of caller.
