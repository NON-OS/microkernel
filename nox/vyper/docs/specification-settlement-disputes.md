# Work settlement: disputes and bounties

This page specifies the disputes and bounties of `NoxWorkSettlement`.

## Disputes and bounties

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
`closed`, `bountyOf`, and the getters of the state listed in
[`specification-settlement.md`](specification-settlement.md).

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
