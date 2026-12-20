# Internal review of NoxWorkSettlement: scope and method

This page covers what the review of NoxWorkSettlement read, how it read it,
the external surface, what it looked for and did not find, and what stays
open or assumed.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Re-read | a second pass, before this tree was published: `settle_disputes.vy`, and the jury gate in `settle_listings.vy`, `settle_orders.vy` and `settle_bounties.vy` |
| Files | `nox/vyper/src/NoxWorkSettlement.vy`, `settle_ledger.vy`, `settle_pools.vy`, `settle_listings.vy`, `settle_orders.vy`, `settle_channels.vy`, `settle_channel_views.vy`, `settle_disputes.vy`, `settle_bounties.vy`, `settle_bounty_close.vy`, `fee_split.vy`, `channel_vouchers.vy`, `eip712_sig.vy`, `nox_flow.vy` (1,615 lines without `nox_flow.vy`) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Specification | `formal/Formal/Nox/Ledger.lean`, `Orders.lean`, `OrdersInv.lean`, `OrdersRun.lean`, `Bounty.lean`, `BountyInv.lean`, `BountyRun.lean`; `nox/vyper/docs/specification-settlement.md` |
| Audit-scope questions | 1, 2, 6 (in part), 7 |

## Method

Line by line read of every exported function and every internal function
it reaches; time guards checked pairwise; signature recovery read against
EIP-712 and the secp256k1 order; every rounding traced to where its
remainder goes; each external call checked for reentry. The paired bond
and jury are read only as far as this contract calls them; their own
reviews follow.

## Surface

| Area | Functions | Who |
|---|---|---|
| Listings | `list`, `delist`, `listingOf` | a machine with an active bond, by its operator statement; `delist` by its operator |
| Orders | `buy`, `buyEscrowed`, `confirm`, `collect`, `orderOf` | anyone buys; the buyer confirms; anyone collects after the window |
| Channels | `open`, `topUp`, `settle`, `close` | anyone opens and tops up; anyone settles signed vouchers; anyone closes after expiry plus grace |
| Disputes | `contest`, `challengeScore`, `onVerdict` | the buyer contests a held order; anyone challenges a score, one jury at a time per listing; only the paired jury calls back |
| Bounties | `post`, `claimBounty`, `openVault`, `lapseBounty` | anyone posts; a bonded machine claims; the poster opens the vault; anyone lapses after the reveal end |
| Ledger | `withdraw_credit`, `claim_pool`, `roll_pool` | a credit holder; a weighted account; anyone for an unweighted past pool |

Sender checks are per object (buyer, poster, operator of the machine) or
the paired jury, fixed at construction. No owner, admin, pause, setter or
upgrade path (`tests/test_autonomy.py`, `tests/test_no_privilege.py`).

## Not found

No path credits an address other than a payee, the team, a juror, a
pool, a buyer, a disputer, a poster or the owner of a bonded machine,
and the only send that is not a credit withdrawal or a pool claim goes
to DEAD (W6); no voucher pays past its deposit; no listing changes after
it is made.

## Open

- None. `slashFor`, `lock` and `unlock` are read in `NoxMachineBond.md`.

## Residual assumptions

- The EVM, keccak-256 and secp256k1 as specified.
- $NOX transfers move the exact amount.
- The OS signs vouchers as `userland/nonos_nox_meter` does and shows
  every refusal named in [the findings](NoxWorkSettlement-findings.md).
