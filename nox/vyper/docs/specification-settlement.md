# Work settlement

This page specifies `NoxWorkSettlement`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxWorkSettlement

Purpose: one escrow for what machines sell: listings, paid and escrowed
orders, pay-per-use channels, disputes and bounties, with a fixed fee.

State: `credit` and `total_credit`, `held` (escrowed payments, jury fees
and deposits), `pooled` (fee pools), per epoch and pool the pot and the
weights, listings, orders, channels, disputes and bounties. Immutables:
token, bond, jury, `team`, `genesis`, `cap_start`, `cap_ceiling`,
`juryFee`.

### Fee and ledger

Every payment that settles pays the payee the amount less a fee of
`amount // 10`. Of the fee, `fee * 3 // 10` is credited to `team`, `fee //
5` goes to the epoch creator pool and the rest to its work pool
(`nox/vyper/src/fee_split.vy`). Held funds may never exceed `cap()`, which is
`min(cap_ceiling, cap_start * 2^years)` with `years` the whole years since
deployment. An epoch is 7 days from deployment.

| Function | Caller | Effect |
|---|---|---|
| `withdraw_credit(to)` | credit holder | Sends all of the credit of the caller. |
| `claim_pool(pool, epoch, to)` | weighted account | After the epoch ends, sends `pot * weight // total`; the last weight to claim takes what is left. Pool 1 is work, 2 is creators. |
| `roll_pool(pool, epoch)` | anyone | Moves an ended pool with no weight into the current epoch. |

### Listings and orders

A listing is created from a LISTING statement (kind 1) signed by an
the operator of active machine under its current release and newest
attestation; its id is `keccak256(abi_encode(keccak256("NONOS.nox.listing.v1"),
chain id, settlement, machine id, contentHash, salt))`. Its stake, at
least the seat lock of the bond, stays locked in the bond while the listing or
any order or challenge against it is open. Price models: 0 free, 1 paid,
2 per use, 3 escrowed; kinds 1 to 4.

| Function | Caller | Effect |
|---|---|---|
| `list(l, s, sig) -> bytes32` | anyone with the signed statement | Creates the listing and locks its stake. |
| `delist(lid)` | machine operator | Deactivates the listing; the stake is unlocked once nothing rests on it. |
| `buy(lid, max_price) -> bytes32` | anyone | Paid listing: pulls the price and settles it at once to the payout address. |
| `buyEscrowed(lid, max_price) -> bytes32` | anyone | Escrowed listing: holds the price for a 3-day delivery window. |
| `confirm(oid)` | buyer | Pays a held order. |
| `collect(oid)` | anyone | Pays a held order after its window. |
| `contest(oid)` | buyer | Within the window, pays the jury fee and opens a jury on the order, the machine of the listing excluded. |
| `challengeScore(lid) -> bytes32` | anyone | Pays the jury fee and a deposit equal to the stake of the listing and opens a jury on the claim hash of the listing. Challenge n of a listing (`scoreChallenges`, at most 2^32) opens its jury on the subject keccak256(abi_encode(lid, n)), so a listing whose score jury failed can be challenged again; one at a time ("challenge open"). |

### Channels

| Function | Caller | Effect |
|---|---|---|
| `open(payee, lid, amount, expiry, reclaim_to) -> bytes32` | payer | Pulls a deposit; `expiry` must be more than a day ahead; a listing named must be an active per-use listing paying `payee`. |
| `topUp(cid, amount)` | anyone | Adds to the deposit before expiry. |
| `settle(vs, sigs)` | anyone | For up to 64 vouchers signed by their payers, pays the excess of the cumulative total of each voucher over what the channel has settled, less the fee; a valid voucher at or below the settled total is skipped. |
| `close(cid)` | anyone | One day after expiry, credits the unsettled rest to the reclaim address. |

Vouchers are EIP-712 typed data under the domain `"NONOS Settlement"`,
version `"1"`: `Voucher(bytes32 channelId,address payer,address
payee,bytes32 listingId,bytes32 unit,uint256 cumulative,uint64 seq,uint64
expiry,bytes32 usageRoot)`. A voucher is valid when its channel is open
and within expiry plus one day, its payer, payee, listing and expiry are
those of the channel, its cumulative total is at most the deposit, its unit is
those of the listing, and it recovers to the payer. `seq` and `usageRoot` are
signed and not checked: a settlement pays only the excess of the
cumulative total over what is already settled, so an old, repeated or
reordered voucher pays nothing whatever its `seq`.

### Disputes and bounties

| Function | Caller | Effect |
|---|---|---|
| `post(vault_commit, reward, claim_end, reveal_end) -> bytes32` | anyone | Pulls the reward and the jury fee; the reveal window must end at least a day after the claim window. The stake lock of each claim is the seat lock of the bond at posting. |
| `claimBounty(bid, s, sig)` | anyone with the signed statement | Before `claim_end`, records a CLAIM statement (kind 4, body the solution) of a machine not yet claiming, at most 8 claims, and locks its stake. |
| `openVault(bid, vault_hash, vault_key)` | poster | Between the two window ends, reveals the vault against the commitment; with no claims the pot returns to the poster, otherwise a jury opens with every claimant excluded. |
| `lapseBounty(bid)` | anyone | After `reveal_end` with the vault unopened, shares reward and jury fee equally among the claimants' owners (the first takes the remainder), or returns them to the poster with no claims. |
| `onVerdict(jid, outcome, failed, winners)` | jury | Applies a verdict, below. |

Verdicts. Bit 0 of an order or score outcome means the machine claim
holds; bit i of a bounty outcome marks claim i as passing.

| Subject | Holds or passing | Does not hold or none passing | Jury failed |
|---|---|---|---|
| contested order | seller paid less the fee | buyer refunded, machine slashed for the buyer | buyer refunded, fee refunded |
| score challenge | deposit to the listing payout | deposit back, machine slashed for the challenger, listing ended | fee and deposit refunded |
| bounty | reward to the owner of the earliest passing claim, less the fee | reward back to the poster | reward and fee back to the poster |

Unless the jury failed, the jury fee is shared equally by `winners` (the
owners of the jurors who voted with the verdict), each also gaining one
unit of weight in the work pool of the epoch; the remainder, or all of it with
no winner, is sent to the unspendable `DEAD` address
0x000000000000000000000000000000000000dEaD with `SentToDead(amount,
reason)` (1 no winner, 2 remainder; review T1b). Nobody can spend from
that address, but the $NOX total supply is not reduced, unlike the burns
of review T1. A machine already slashed is not
slashed again; the verdict stands.

Views: `cap`, `epoch_now`, `pool_share`, `pool_claimed`, `listingOf`,
`orderOf`, `openNonce`, `channelOf`, `deposited`, `settled`, `expiryOf`,
`closed`, `bountyOf`, and the getters of the state above.

Events: `FeeTaken`, `CreditWithdrawn`, `PoolClaimed`, `PoolRolled`,
`Listed`, `Delisted`, `Purchased`, `OrderClosed`, `ChannelOpened`,
`ChannelToppedUp`, `ChannelSettled`, `ChannelClosed`, `ScoreChallenged`,
`SentToDead`, `BountyPosted`, `BountyClaimed`, `VaultOpened`,
`BountyClosed` (outcome 1 won, 2 unmet, 3 lapsed, 4 void).

Reverts: `"not paired"`, `"zero address"`, `"bad cap"`, `"over cap"`,
`"too few machines"` (`buyEscrowed`, `challengeScore`, `post`; review J2),
`"listing exists"`, `"bad listing"`, `"stake too small"`, `"bad
statement"`, `"machine inactive"`, `"unknown listing"`, `"wrong price
model"`, `"not operator"`, `"price above"`, `"not buyer"`, `"wrong
state"`, `"too early"`, `"too late"`, `"bad expiry"`, `"payee mismatch"`,
`"unknown channel"`, `"bad voucher"`, `"bad windows"`, `"zero amount"`,
`"too many claims"`, `"already claimed"`, `"not poster"`, `"vault
mismatch"`, `"not jury"`, `"unknown dispute"`, `"unknown pool"`, `"epoch
not over"`, `"nothing to claim"`, `"pool has weight"`, `"nothing to
roll"`, `"nothing to withdraw"`, and `nox_flow` reasons.

| Constant | Value |
|---|---|
| fee | 10% of each payment (`FEE_DIVISOR` 10) |
| split of the fee | team 30%, creators 20%, work the rest |
| `EPOCH` | 7 days |
| `DELIVERY_WINDOW` | 3 days |
| channel grace | 1 day |
| vouchers per `settle` | 64 |
| claims per bounty | 8 |
| reveal window after claim window | at least 1 day |
