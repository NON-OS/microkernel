# Earning NOX

Every NOX the Agora moves passes through `NoxWorkSettlement` and `NoxMachineBond` as a credit its holder withdraws: a seller is credited the price less a fee of one tenth, and the fee splits to the team address, a creator pool and a work pool, to the wei. The split is a constant of the code, proved in Lean and checked against the compiled bytecode; nothing in the set can change it. None of this runs on a public network yet: the set is not deployed ([README](README.md#status-first)).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    buyer[Marketplace and wallet]:::ring3
    meter[meter signs approve and buy]:::ring3
    settle[NoxWorkSettlement.buy]:::trusted
    payout[payout address credit]:::trusted
    team[team credit]:::trusted
    creators[creator pool of the epoch]:::trusted
    work[work pool of the epoch]:::trusted
    hosts[settle PURCHASED, order proven at the anchor]:::ring3
    install[install through the kernel]:::ring0
    refused[unpaid: EIO or ENOENT]:::refused
    buyer -->|BUY START| meter
    meter -->|price pulled, at most max_price| settle
    settle -->|price less 10 percent| payout
    settle -->|30 percent of the fee| team
    settle -->|20 percent of the fee, weighted to the payout| creators
    settle -->|the rest of the fee| work
    settle -->|Purchased event| hosts
    hosts -->|stored order matches the event| install
    hosts -->|order differs or no event| refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The machine bond

A machine must be bonded to sell, claim bounties or sit on a jury ([os-features.md](../../nox/os-features.md)). `register` is sent by the operator the TPM quote binds, pulls at least the minimum bond, refuses a bond over the cap, and checks the quote through `NoxQuoteCheck` ([`nox/vyper/src/bond_admit.vy:111`](../../../nox/vyper/src/bond_admit.vy#L111 "register")). The seat lock, one tenth of the minimum bond, is the unit for listing stakes, bounty claims and attestations ([`nox/vyper/src/NoxMachineBond.vy:324`](../../../nox/vyper/src/NoxMachineBond.vy#L324 "seatLock")). The bond weighs in jury draws after a 7-day warm-up, and `withdrawBond` credits it 21 days after `requestExit` ([`nox/vyper/src/bond_state.vy:47`](../../../nox/vyper/src/bond_state.vy#L47 "EXIT_DELAY"), [`nox/vyper/src/bond_exit.vy:115`](../../../nox/vyper/src/bond_exit.vy#L115 "withdrawBond")). There is no emission: the only income of a bond is its share of other slashes, moved to the owner by `claimRewards` ([`nox/vyper/src/bond_exit.vy:147`](../../../nox/vyper/src/bond_exit.vy#L147 "claimRewards")).

## List and buy

`list` locks a stake of at least one seat lock in the bond of the machine until the listing is delisted and every open order or challenge on it closes ([`nox/vyper/src/settle_listings.vy:67`](../../../nox/vyper/src/settle_listings.vy#L67 "list")). `buy` takes the listing id and the highest price the buyer accepts, pulls the price, and settles at once: the payout address is credited the price less the fee, and a free listing moves nothing ([`nox/vyper/src/settle_orders.vy:59`](../../../nox/vyper/src/settle_orders.vy#L59 "buy")). A paid order has no refund call. One purchase covers every release of a catalogue entry, since the content hash of the listing is the id of the entry ([os-features.md](../../nox/os-features.md)). In the OS the wallet starts BUY on the meter, which signs the approve and then the buy ([`userland/capsule_wallet_nonos/src/wallet/order/work_buy.rs:49`](../../../userland/capsule_wallet_nonos/src/wallet/order/work_buy.rs#L49 "buy_work")).

## The fee and its split

The fee is `amount // 10`. Of it, the team takes `fee * 3 // 10`, the creators `fee // 5`, and the work pool the rest, so the three parts sum to the fee for every amount.

[`nox/vyper/src/fee_split.vy:32-39`](../../../nox/vyper/src/fee_split.vy#L32-L39 "parts")

```python
@internal
@pure
def parts(fee: uint256) -> Parts:
    # fee <= 2**256 // 10 for every fee taken, so fee * 3 cannot overflow
    # (no_overflow); team + creators <= fee (no_underflow).
    team: uint256 = fee * 3 // 10
    creators: uint256 = fee // 5
    return Parts(fee=fee, work=fee - team - creators, creators=creators, team=team)
```

[`formal/Formal/Nox/Fee.lean:64-66`](../../../formal/Formal/Nox/Fee.lean#L64-L66 "split_sum")

```lean
theorem split_sum (a : Nat) :
    (split a).work + (split a).creators + (split a).team = feeOf a :=
  parts_sum (feeOf a)
```

The same file bounds each part: team and creators within one wei of 30% and 20%, work at most 1.8 wei over 50% (`work_bounds`), exact when the fee is a multiple of ten wei (`split_exact`), and no overflow below 2^256 ([`formal/Formal/Nox/Fee.lean:84`](../../../formal/Formal/Nox/Fee.lean#L84 "work_bounds")). The halmos check `check_split_is_lean_parts` shows the compiled split equals those parts for every uint256 (row E-5 of [privacy.md](../../release/0.9.4/privacy.md#nox-and-the-agora)).

```mermaid
%%{init: {'theme':'neutral', 'themeVariables': {'xyChart': {'plotColorPalette': '#555555'}}}}%%
xychart-beta
    title "Split of the 10 percent fee"
    x-axis [work, team, creators]
    y-axis "percent of the fee" 0 --> 60
    bar [50, 30, 20]
```

## The pools

`_settle` credits the payee and the team, adds the two pool parts to the pots of the current 7-day epoch, and weighs the creator and the worker it is given by the fee ([`nox/vyper/src/settle_ledger.vy:125`](../../../nox/vyper/src/settle_ledger.vy#L125 "_settle")). `buy`, `confirm`, `collect` and channel `settle` name the payout address as creator and no worker, so a sale weighs only the creator pool. The work pool gains one unit of weight for each owner of a juror who voted with a settlement verdict ([`nox/vyper/src/settle_disputes.vy:140`](../../../nox/vyper/src/settle_disputes.vy#L140 "_pay_jurors")).

After an epoch ends, each weighted account calls `claim_pool` for `pot * weight // total`, and the last to claim takes what is left; a pool that ended with no weight is moved forward by anyone with `roll_pool` ([`nox/vyper/src/settle_pools.vy:99`](../../../nox/vyper/src/settle_pools.vy#L99 "claim_pool"), [`nox/vyper/src/settle_pools.vy:123`](../../../nox/vyper/src/settle_pools.vy#L123 "roll_pool")). Credit leaves by `withdraw_credit` to any address the holder names ([`nox/vyper/src/settle_pools.vy:83`](../../../nox/vyper/src/settle_pools.vy#L83 "withdraw_credit")).

## Pay per use

A payer opens a channel with a deposit and an expiry more than a day ahead; a listing named must be an active per-use listing paying that payee ([`nox/vyper/src/settle_channels.vy:71`](../../../nox/vyper/src/settle_channels.vy#L71 "open")). Anyone may `settle` up to 64 vouchers the payer signed: each pays the excess of its cumulative total over what is settled, less the fee, so a replayed or reordered voucher pays nothing ([`nox/vyper/src/settle_channels.vy:124`](../../../nox/vyper/src/settle_channels.vy#L124 "settle")). One day after expiry, `close` credits the rest to the reclaim address ([`nox/vyper/src/settle_channels.vy:154`](../../../nox/vyper/src/settle_channels.vy#L154 "close")). The OS has no payee side for vouchers ([os-features.md](../../nox/os-features.md)).

## Escrow and contests

`buyEscrowed` holds the price for a 3-day delivery window ([`nox/vyper/src/settle_orders.vy:81`](../../../nox/vyper/src/settle_orders.vy#L81 "buyEscrowed")). The buyer pays it out with `confirm`, or anyone with `collect` once the window has passed ([`nox/vyper/src/settle_orders.vy:118`](../../../nox/vyper/src/settle_orders.vy#L118 "collect")). Within the window the buyer may `contest`, paying the jury fee: if the delivery holds the seller is paid; if not, the buyer is refunded and the machine slashed, half its bond to the buyer; if the jury fails, the buyer gets back price and fee ([`nox/vyper/src/settle_disputes.vy:82`](../../../nox/vyper/src/settle_disputes.vy#L82 "contest"), [`nox/vyper/src/settle_disputes.vy:162`](../../../nox/vyper/src/settle_disputes.vy#L162 "_dispute_verdict")). `challengeScore` puts the claimed score of a listing before a jury against a deposit equal to its stake ([`nox/vyper/src/settle_disputes.vy:102`](../../../nox/vyper/src/settle_disputes.vy#L102 "challengeScore")).

Encrypted packages are sold by the separate `NoxChunkEscrow`, with per-chunk disputes and whole refunds ([os-features.md](../../nox/os-features.md)).

## Bounties

A poster pays the reward and the jury fee and commits to a hidden test vault ([`nox/vyper/src/settle_bounties.vy:86`](../../../nox/vyper/src/settle_bounties.vy#L86 "post")). Up to 8 bonded machines claim before the claim window ends, each locking one seat lock ([`nox/vyper/src/settle_bounties.vy:127`](../../../nox/vyper/src/settle_bounties.vy#L127 "claimBounty")). The poster opens the vault and a jury re-runs the tests; the owner of the earliest passing claim is paid the reward less the fee, or the reward returns to the poster when none passes ([`nox/vyper/src/settle_bounty_close.vy:58`](../../../nox/vyper/src/settle_bounty_close.vy#L58 "onVerdict")). A poster who never opens the vault forfeits reward and fee in equal parts to the owners of the claimants, or gets both back when no one claimed ([`nox/vyper/src/settle_bounty_close.vy:27`](../../../nox/vyper/src/settle_bounty_close.vy#L27 "lapseBounty")). The proof bounty of `NoxProofBounty` takes no fee ([economics](../../../nox/vyper/docs/economics.md)).

## Limits

- Nothing here has run end to end on a booted image: rows E3 to E6 are open ([gates](../../release/0.9.4-gates-city.md)).
- The jury fee, the minimum bond and both caps are deployment parameters with no deployment yet, so this page gives no amount.
- Held funds may not exceed a cap that doubles each year up to a ceiling; a payment over it reverts ([`nox/vyper/src/settle_ledger.vy:106`](../../../nox/vyper/src/settle_ledger.vy#L106 "_hold")).
- A sale weighs no machine in the work pool, so the work pool reaches jurors only.

## Check it yourself

```sh
sed -n "/^FEE_DIVISOR/p;/^def parts/,/^$/p" nox/vyper/src/fee_split.vy
(cd nox/vyper && tools/run_halmos.sh)
(cd formal && lake build)
```
