# Internal review: NoxWorkSettlement

Internal code review. See `nox/vyper/docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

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

## Findings

Severity: High (funds lost or taken), Medium (funds locked or a rule
broken under a plausible condition), Low (a narrow condition or a cost),
Note (a property to state, no change).

### W1 (Note) Time guards are disjoint

`contest` needs now < heldUntil and `collect` needs now >= heldUntil.
Channel `settle` needs now < expiry + GRACE and `close` needs now >=
expiry + GRACE; `topUp` needs now < expiry. A bounty is claimed before
`claimEnd`, its vault opened in [claimEnd, revealEnd), and lapsed from
revealEnd on. No block admits both members of a pair. Tests:
`test_last_second_settle_and_close_lose_nothing`,
`test_top_up_and_expiry_rules`, `test_escrow_confirm_collect_and_stake_release`.

### W2 (Note) Voucher signatures

The digest is EIP-712 with the chain id and this contract in the domain.
`recover` refuses a signature that is not 65 bytes, an s above n/2 and a
v other than 27 or 28; a zero recovery never matches, since every channel
has a nonzero payer. A voucher binds channel, payer, payee, listing,
unit and expiry; its cumulative amount never exceeds the deposit, and a
cumulative at or below the settled amount pays nothing, so a replay is
inert. Tests: `test_forged_overdrawn_and_high_s_refused`,
`test_settle_split_replay_and_close`.

### W3 (Low) A channel on an unlisted id is a plain prepaid channel

`open` checks the payee against the listing only when the listing id is
registered, and `settle` checks the unit only then. A channel on any
other id takes any payee and any unit. It moves only what its payer
signs, but it is not a purchase of a listing; the OS must not read it as
one. Test: `test_listing_channel_requires_per_use_and_payout`.

### W4 (Medium, fixed) A failed jury on an order decides for the buyer

When the jury of a contested order fails, the buyer is refunded the
price and the jury fee, and the seller is neither paid nor slashed. At the first
pass a jury failed at once on a young network, so every
contested order refunded the buyer. Now `buyEscrowed`,
`challengeScore` and `post` refuse while the jury is not ready
(`NoxJury.md` J2), so an escrowed order exists only while at least 25
machines count. Tests: `test_settlement_starts_no_jury_work_while_short`,
`test_an_open_dispute_is_not_refused_and_a_failed_panel_refunds`.

The rule itself stays: `contest` is not gated, so a count that falls
before the draw still fails the jury and refunds the buyer, and a seated
jury made to fail by withheld reveals costs at least three seat locks a
round (J4). A score challenge whose jury failed may be raised again,
one jury at a time, each with a distinct subject 
(`test_a_listing_whose_score_jury_failed_is_challenged_again`).

### W5 (Note) Payout is the one listed

A listing cannot change after `list`: its payout, price and unit are
stored once. `collect` and `confirm` read the payout at payment time and
get the listed one. A held order pays even if the machine left the bond
since; the buyer remedy is `contest` inside the window. Tests:
`test_paid_install_settles_exactly`, `test_inactive_machine_cannot_sell`.

### W6 (Note) Rounding never pays more than was set aside

The fee is a tenth of the amount; team 3/10 and creators 1/5 of it are
floored and work takes the remainder, so the parts sum to the fee.
Juror shares are floored and the remainder, or the whole fee when no
juror won, is sent to the DEAD address, not the team 
(`test_a_jury_fee_remainder_is_sent_to_dead_not_the_team`). A pool
claim is floored except for the last weighted claimer, who takes exactly
what is left. A lapsed bounty gives the remainder to its first claimant.
Tests: `test_settle_credits_exact_parts`, `test_pool_pays_out_exactly`,
`test_unweighted_pool_rolls_forward`.

### W7 (Note) Bounty winners are paid to the bond owner

`onVerdict` and `lapseBounty` credit `bond.ownerOf(machine)`. A claim
locks part of the bond, and the bond refuses to exit while anything is
locked, so the owner is still set when the bounty closes. A poster who
never opens the vault loses the pot to the claimants at the reveal end.

### W8 (Note) Exact amounts and reentry

Token moves go through `nox_flow`, which reverts on any transfer that
moves another amount (`test_fee_token_refused`). Every exported function
that changes state is `@nonreentrant` except `roll_pool`, which makes no
external call. The external calls are to $NOX, the paired bond (lock,
unlock, slash, reads) and the paired jury (open), all fixed at
construction (`test_pairing_required`).

### W9 (Low) The cap can refuse a purchase or a channel

`buy`, `buyEscrowed`, `open`, `topUp`, `post` and the dispute deposits
hold funds under the cap of the day, which starts at deployment and
doubles yearly to the ceiling (`test_cap_doubles_yearly_to_ceiling`,
`test_hold_over_cap_reverts`). A refused call charges nothing; the OS
must show the refusal.

### W10 (Note) Solvency

`tests/test_market_invariant.py` drives the bond, this contract and the
jury together under random sequences and checks after each step that no
token is made or lost, the bond is solvent, and this contract holds
exactly its credits, held funds and pools. `OrdersInv.lean` and
`BountyInv.lean` prove the invariants of orders and bounties on the
model; `tests/test_ledger_invariant.py` covers the ledger alone.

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
  every refusal named above.
