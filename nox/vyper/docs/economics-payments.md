# Economics: the token, the fee and the pools

This page covers the token the set takes, the fee charged on each payment,
and the pools the fee pays into.

## Token

The set holds $NOX and deploys no token of its own. The contracts call
only its `transfer`, `transferFrom` and `balanceOf`, and the deposit
forwarder its `approve` (`grep -nE
"\.(transfer|transferFrom|balanceOf|approve)\(" src/*.vy`). Payments into the set
are transfers between an account and a contract, which $NOX does not
tax. In the bond, settlement, jury, registry, proof bounty and chunk
escrow, `nox/vyper/src/nox_flow.vy`
measures the balance before and after every transfer and reverts when the
change differs from the amount, so a taxed transfer, such as a payout to
the listed Uniswap V2 pair, reverts rather than arrive short. The shielded
pool does not use `nox_flow.vy` (see `threat-model.md`).

`nox/vyper/tools/deploy_plan.py` refuses a token without 18 decimals or with a
supply of 2^61 * 10^9 base units or more. At 18 decimals that bound is
about 2.306 billion tokens (`python3 -c "print(2**61 * 10**9 / 10**18)"`).
$NOX has no mint function, so its supply cannot rise past the bound once
the check passes.

## Fee on payments

Every payment the settlement or the chunk escrow settles carries a fee of
10%, rounded down.
The payee is credited the rest. The fee is split as follows
(`nox/vyper/src/fee_split.vy`, `formal/Formal/Nox/Fee.lean`):

| Part | Share of the fee | Computed as | To |
|---|---|---|---|
| team | 30% | `fee * 3 // 10` | `team`, an address fixed at deployment that only receives credit |
| creators | 20% | `fee // 5` | the creator pool of the epoch |
| work | 50% | `fee - team - creators` | the work pool of the epoch |

The three parts sum to the fee for every amount (`split_sum`); each part
is within one wei of its share (`team_bounds`, `creators_bounds`), the
work part within 1.8 wei above 50% (`work_bounds`); none overflows below
2^256 (`no_overflow`). The halmos check `check_split_is_lean_parts` shows
the compiled code computes exactly the parts `Fee.lean` defines.

A payment is settled, and the fee taken, by `buy`, by `confirm` or
`collect` of an escrowed order, by an order verdict that the delivery
holds, by `settle` of channel vouchers, by a bounty verdict that pays
the winning claim, and by the chunk escrow `release`. The proof bounty
takes no fee.

## Pools

Pools are kept per 7-day epoch counted from deployment. After an epoch
ends, each weighted account claims `pot * weight // total weight`; the
last account to claim takes what is left, so a pool pays out exactly its
pot. A pool that ended with no weight is moved into the current epoch by
anyone with `roll_pool`.

| Pool | Weight comes from | Weight per event |
|---|---|---|
| creators | the payout address of a paid or escrowed listing, and the payee of a channel, on each settled payment | the fee of that payment |
| work | the owner of each juror who voted with a settlement verdict (orders, score challenges, bounties) | 1 |
| chunk escrow creators and work | the payee of each released order, in the escrow pools | the fee of that payment, in each pool |

The winning payment of a bounty adds weight to neither pool, so its pool parts
reach claimants only through weight added in the same epoch by other
events, or roll forward.

The chunk escrow keeps its own pools (`settle_pools.vy` initialised in
`NoxChunkEscrow`), claimed and rolled as the settlement are. It has no
jurors, so its work pool is weighted to the payee like its creator pool,
and no part of a fee is left without weight.
