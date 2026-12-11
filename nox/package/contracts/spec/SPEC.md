# NOX work settlement: specification

Status: DESIGNED. Contracts TO BUILD under `nox/package/contracts/src`. The
interface is `abi/NOX_WORK_V1.md`; this page says what each operation does,
in the order state changes, and what it refuses.

## Purpose

Everything runs on the machine of the user; NOX is not a fee for compute. It is
how people pay each other for what their machines built and learned, and
how a machine puts collateral behind what it signs. A free village runs
locally without NOX. A bonded machine (a city) can publish, sell, take
bounties and sit on juries: the bond is its licence.

## Parameters

| Name | Value | Changed by |
|---|---|---|
| EXIT_DELAY | 21 days | nobody (constant) |
| WARMUP | 7 days | nobody (constant) |
| JURY_SIZE | 5 | constant |
| JURY_MAJORITY | 3 | constant |
| MAX_FEE_BPS | 1000 | constant |
| MAX_CLAIMS | 8 per bounty | constant |
| EPOCH | 7 days from deployment | constant |
| GRACE | 1 day after channel expiry | constant |
| DRAW_DELAY | 5 blocks | constant |
| COMMIT_WINDOW, REVEAL_WINDOW | 2 days each | constant |
| APPEAL_WINDOW | 2 days after a verdict | constant |
| APPEAL_SEATS | an appeal deposits 5 seat locks | constant |
| DELIVERY_WINDOW | 3 days for escrowed orders | constant |
| minBond | set at deployment | timelock |
| feeBps | set at deployment, ≤ 1000 | timelock |
| juryFee | set at deployment | timelock |
| seatLock | `minBond / 10`, locked per jury seat | follows minBond |
| bond cap, settlement cap | guarded launch ceilings | timelock (raise or lower) |

## NoxMachineBond

**register.**
1. Not paused.
2. `machineId` is derived from `ekHash`. It must never have been
   registered or slashed.
3. The enrolment leaf must be under an accepted root.
4. The release must be published and not revoked.
5. `refBlock` must be among the last 256 blocks.
6. The quote must parse and match (`TPM-QUOTE.md`), and the P-256 signature
   must verify.
7. `amount ≥ minBond`, and the total bond after it must be ≤ the bond cap.
8. The NOX is pulled from the caller; the balance change must equal
   `amount`.
9. The machine is stored: operator, owner, AK, release, attestation 0,
   bond. The bond starts warming (below); it shares slashes and the
   jury pool at once but weighs nothing in the draw until it is warmed.

**reattest.** Callable by the operator.
- Same checks as registration, under the stored AK.
- It appends an attestation and sets the current release.
- A machine that was inactive because its release was revoked becomes
  active again.

**topUpBond.**
- Anyone may top up an active machine that is not exiting, within the cap.
- The new NOX starts warming. Warming restarts the wait for all of the
  the bond of the machine still warming: `warmAt = now + WARMUP`.

**warm.** Anyone may call it for an active machine once `now ≥ warmAt`.
- It moves the whole warming bond of the machine into the draw tree.
- Before `warmAt` it reverts `NotWarm(warmAt)`; with nothing warming,
  `NothingWarming(machineId)`.

**requestExit.** Callable by the owner.
- Sets `exitAt = now + 21 days`.
- Removes the machine draw weight and anything still warming.
- From then on the machine cannot take new locks.
- It stays slashable until withdrawn.

**withdrawBond.** Callable by the owner once `now ≥ exitAt` and
`locked = 0`.
- Credits the bond to the owner.
- The machine is closed forever; its ekHash cannot register again.

**Locks.** Only the settlement and the jury may call these.
- `lock(machineId, amount)` requires `free = bond − locked ≥ amount` and an
  active machine.
- `unlock` returns the amount.

**slash(machineId, reason, prover).** Callable by a proof function here, or
by the settlement or jury for a lost jury. The whole bond `b` is taken:
1. `b/2` is credited to the prover.
2. The other half goes to `rewardPerBond` over the remaining active bond, or
   to the treasury if that is zero.
3. The weight of the machine is removed and it is marked slashed.
4. Any of its open locks are void, and the settlement treats a slashed
   the listings of the machine as delisted.

**Honest-machine rewards.**
- `rewardPerBond` accumulates per unit of active bond.
- The accrued share of a machine is settled into the credit of the owner on every
  change to its bond, and on `withdrawCredit`.

## NoxWorkSettlement

**list.**
1. The Statement must be of kind LISTING, from an active machine, with
   `subject = listingId` and `body = keccak(abi.encode(listing))`.
2. Its `release` and `attestation` must match the current ones of the machine.
3. `stake ≥ minBond / 10` is locked in the bond.
4. The listing must not already exist.

**delist.** Callable by the operator.
- Unlocks the stake.
- Open escrowed orders and challenges complete as normal: the stake stays
  locked until they do.

**buy** (PAID).
1. `price ≤ maxPrice`.
2. The price is pulled.
3. The fee is split (see Fees); `price − fee` is credited to the payout.
4. The creator weight for the epoch grows by `fee`.
5. `Purchased` is emitted. Its `orderId` is the receipt the installer
   checks.

**buyEscrowed** (ESCROWED).
- Pulls the price and holds it.
- Then exactly one of these happens:
  - the buyer calls `confirm`, which pays out as for `buy`;
  - after `DELIVERY_WINDOW`, the payout calls `collect`, which pays out the
    same way;
  - the buyer calls `contest` within the window and pays `juryFee`, which
    opens a jury on bit 0: "the delivered artifact matches `contentHash`
    and passes its sealed tests".
- If the jury upholds the delivery: the jury fee of the buyer pays the jurors and
  the order pays out.
- If the jury rejects it:
  - the price is refunded;
  - the jury fee of the buyer pays the jurors;
  - the machine is slashed with reason LOST_JURY, with the buyer as prover,
    so half the bond reaches the buyer.
- If the jury fails: the price is refunded and the jury fee is returned.

**challengeScore** (packs). Anyone can challenge.
- The challenger deposits `stake + juryFee`, which opens a jury on bit 0:
  "the score in `claimHash` reproduces in deterministic mode on the
  published benchmark".
- If the jury upholds the score: the stake share of the deposit is credited
  to the payout, and the jury fee pays the jurors.
- If the jury rejects it: the machine is slashed with the challenger as
  prover, the stake share of the deposit is returned, and the jury fee pays
  the jurors. The listing is delisted.

**Channels.** `open`, `topUp`, `settle` and `close` behave as the meter
already expects (`userland/nonos_nox_meter/README.md`).
- **open:**
  - `channelId` is derived from `openNonce[payer]++`;
  - `amount > 0` and `expiry > now + GRACE`;
  - if `listingId` names a listing, it must be PER_USE and the payee must
    be its payout;
  - the amount is pulled.
- **settle:** for each voucher:
  - it must be signed by the payer of the channel under the Settlement domain;
  - its fields must equal those of the channel;
  - `now < expiry + GRACE`, the moment `close` opens;
  - `cumulative ≤ deposited`;
  - a voucher at or below `settled` is skipped, not refused, so stale
    retries cost no revert.
  Then `paid = cumulative − settled`, the fee is split, `paid − fee` is
  credited to the payee, and `settled = cumulative`.
- **close:** after `expiry + GRACE`, anyone may close. `deposited − settled`
  is credited to `reclaimTo`.

**Bounties.**
- **post:**
  - pulls `reward + juryFee`;
  - `claimEnd > now`;
  - `revealEnd ≥ claimEnd + 1 day`.
- **claimBounty:**
  - takes a CLAIM Statement from an active machine, before `claimEnd`;
  - at most 8 claims, one per machine;
  - locks `seatLock`.
- **openVault:**
  - the poster calls it after `claimEnd` and by `revealEnd`;
  - `vaultCommit` must equal `keccak(VAULT_TAG, bountyId, vaultHash,
    vaultKey)`;
  - it emits the key and opens a jury over the claims, with claimants
    excluded from the draw;
  - with no claims, the reward and jury fee are refunded instead.
- **Verdict:**
  - the earliest claim index whose bit passes wins `reward − fee`;
  - the jurors get `juryFee`;
  - if none passes, the reward returns to the poster and the jury fee pays
    the jurors;
  - if the jury fails, everything returns to the poster.
  Claim locks are released in every case.
- **lapseBounty:**
  - after `revealEnd` with the vault unopened, `reward + juryFee` is split
    equally among claimants and the remainder goes to the first;
  - with no claims, everything returns to the poster.

## NoxJury

**open** (settlement only).
- `juryId` comes from the subject and its round.
- `drawBlock = block.number + DRAW_DELAY`.
- An exclusion set is recorded: the subject machine and any claimants.

**draw.** Anyone may call it once `block.number > drawBlock`.
- If `blockhash(drawBlock)` is zero, more than 256 blocks have passed, so
  the draw block moves forward and nothing else happens.
- Otherwise the seed is `keccak(blockhash, juryId)`. Five distinct machines
  are sampled from the bond-weighted tree, skipping:
  - excluded machines;
  - machines without `seatLock` free.
- Each juror `seatLock` is locked.
- After 64 tries, the jury fails if it does not have five jurors.

**commitVote** and **revealVote.** Each is sent by the juror operator
within its window. The reveal must match the commit.

**resolve.** Anyone may call it after the reveal window, or once all five
have revealed.
- **Outcome:** bit i passes when ≥ 3 reveals set it.
- **Majority jurors:** those whose revealed vote equals the outcome. Each
  earns one work-pool unit for the epoch and an equal share of the jury
  fee.
- **Too few reveals:** with fewer than 3, the seats are released and every
  juror that did not reveal forfeits its seat lock (below). Round 0 then
  reopens as round 1; in round 1, the jury fails and its client is told at
  once.
- **A verdict waits.** The seats stay locked, and the client is not told
  until the verdict is final: after `APPEAL_WINDOW` with no appeal, by
  anyone calling `finalize`, or when the appeal panel resolves.

**Forfeits.** When the verdict of a panel is final, or it fails for want of
reveals, its seats are released and every juror of that panel that did not
reveal, or revealed other than the final verdict, forfeits up to its seat
lock from its free bond (`NoxMachineBond.forfeit`, jury only). The total is
credited in equal shares to the panel jurors that kept their seats; the
remainder, or all of it when none did, goes to every active bond. The
machine stays registered; a slashed or exited machine gives nothing, and a
forfeit never reverts a verdict. Forfeited bond comes off warming bond
first, then off the draw tree.

**appeal.** Anyone, within `APPEAL_WINDOW` of a verdict, once per panel.
- Pulls `APPEAL_SEATS × seatLock` from the appellant into the jury (the jury
  must be fee exempt).
- Opens an appeal panel for the same subject (round 2), excluding the first
  panel exclusions and its five jurors. It is drawn, voted and resolved as
  any panel, but never redrawn.
- Its verdict is final. Upheld: the deposit is credited in equal shares to
  the majority of the appeal panel (to the appellant when there is none).
  Reversed: the deposit is credited back to the appellant and the client is
  told the appeal outcome and majority. If the appeal panel fails, the
  deposit is credited back and the first verdict stands.
- The seats of the first panel are then charged against the final verdict, so a
  reversal charges the first majority and rewards the first minority.
- `withdrawCredit(to)` pays out jury credit. The jury holds only deposits
  and credit (I21).
