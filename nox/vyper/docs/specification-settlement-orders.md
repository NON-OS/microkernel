# Work settlement: fee, listings, orders and channels

This page specifies the fee and ledger, the listings and orders, and the
pay-per-use channels of `NoxWorkSettlement`.

## Fee and ledger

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

## Listings and orders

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

## Channels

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
