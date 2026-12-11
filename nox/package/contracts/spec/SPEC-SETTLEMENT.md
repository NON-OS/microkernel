# NoxWorkSettlement specification

Every NOX the settlement holds is in one of three counters: `held`
(escrow, channels, bounties, dispute deposits), `pooled` (unclaimed epoch
pools) or `totalCredit`. Every inflow raises `held` and is refused above
`cap`. Paused: `list`, `buy`, `buyEscrowed`, `contest`, `challengeScore`,
`open`, `topUp`, `post` and `claimBounty` are refused; nothing else is.

## Fees and pools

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

## Listings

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

## Purchases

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

## Score challenges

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

## Channels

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

## Bounties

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
