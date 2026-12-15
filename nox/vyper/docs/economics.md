# Economics

This page lists where $NOX moves in the set, who pays, who is paid, and
which numbers are constants or deployment parameters. No number here has a
setter. The contracts are specified in `specification.md`.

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

## Chunk escrow

| Event | NOX | To |
|---|---|---|
| `fund`, `fundFrom` | the terms' amount, pulled whole from the caller or the deposit address | held |
| `release` after the 3-day window | the amount less 10% | the credit of the payee; the fee to the team (30%) and the pools of the escrow (70%) |
| `refund` of a disputed order, or of a funded order after its deadline | the whole amount, no fee | the credit of the committed refund address |
| `refund` sweep | everything at the deposit address | the credit of the committed refund address |

A refund takes no fee (`refund_whole`, `formal/Formal/Nox/EscrowRun.lean`).
`fundFrom` takes exactly the terms' amount from the deposit address
(`fundFrom_exact`, `Forwarder.lean`); `orderOf` extra word is therefore
always zero, and NOX sent beyond the amount waits at the address for the
sweep. The bond is neither locked nor slashed by the escrow.

## Proof bounty

| Outcome | Reward | Jury fee |
|---|---|---|
| nothing revealed at `judge` | to the poster | to the poster |
| jury fails, plain or sealed | to the poster | to the poster |
| jury fails, sealed tests never sealed | equal shares to the owners of the revealed claimants, remainder burned (`burn` on the token, review T1) | burned (`burn` on the token, review T1) |
| a revealed claim passes | to the owner of the earliest passing claim | equal shares to the owners of the jurors who voted with the verdict, remainder burned (`burn` on the token, review T1) |
| no revealed claim passes | to the poster | as above |
| sealed tests never sealed, or the verdict sets bit 7 | equal shares to the owners of the revealed claimants, remainder burned (`burn` on the token, review T1) | as above |

Every closing credits exactly the reward and the fee (`payout_whole`,
`formal/Formal/Nox/BountyInv.lean`); the halmos checks
`check_shares_whole`, `check_shares_equal` and `check_shares_none` show the
compiled shares lose and make nothing. The jury fee is a deployment
parameter (`bounty_jury_fee`); the claim lock is one seat lock, fixed when
the bounty is posted. A failed proof is not slashed.

## Jury fees and deposits

| Item | Amount | Paid by | Goes to |
|---|---|---|---|
| settlement jury fee | `juryFee`, deployment parameter | the buyer who contests, the score challenger, or the bounty poster | shared equally by the owners of the jurors who voted with the verdict, remainder to `DEAD`, an address no key controls (review T1b); refunded if the jury fails |
| score challenge deposit | the stake of the listing | the challenger | to the payout of the listing if the score holds; back to the challenger otherwise |
| appeal deposit | 5 seat locks | the appellant | to the owners of the appeal majority if it upholds the decision (remainder to the first); back to the appellant if it reverses or fails |
| seat forfeit | up to 1 seat lock of free bond | each juror that did not reveal the outcome | shared equally by the owners of the jurors who did; the remainder spread over active bond |

## Machine bond

| Number | Value | Kind |
|---|---|---|
| minimum bond | `min_bond` | deployment parameter |
| seat lock | `min_bond // 10` | follows the minimum bond |
| listing stake | at least one seat lock | set per listing |
| bounty claim lock | one seat lock, fixed when the bounty is posted | follows the minimum bond |
| attestation lock | one seat lock for 7 days | follows the minimum bond |
| cap on total bond | `min(bond_cap_ceiling, bond_cap_start * 2^years)` | start and ceiling at deployment; growth by time |
| exit delay | 21 days | constant |
| draw warm-up | 7 days | constant |
| genesis period | 180 days | constant |

A slash takes the whole bond. Half, rounded down, is credited to the
prover (the caller of `proveEquivocation` or `proveContradiction`, the
buyer or score challenger on a lost dispute, or the challenger on a
refuted release). The other half is spread over all active bond in
proportion to bond, or burned when no bond is active (review T1).

Shares are tracked per unit of bond at 10^18 precision (`bond_reward.vy`).
A distribution sets its share aside rounded up and never above its pot; a
the debt of the machine is rounded up and its harvest rounded down. Rounding can
carry a few wei to the next distribution (`undistributed`) and never pays
out more than was set aside (`formal/Formal/Nox/Reward.lean`, `harvest`
and `distribute`). The dust rounding leaves, a few wei per
distribution, stays in `reserved` and `undistributed`; it is neither paid
nor burned.

## Release registry

The registry jury fee and stake are deployment parameters
(`registry_jury_fee`, `registry_stake`). Anchoring is open to anyone and
costs only gas. A challenger pays the fee and the stake:

| Outcome | Stake | Jury fee | Attesters |
|---|---|---|---|
| reproduces | shared equally by the owners of the attesters, remainder burned (`burn` on the token, review T1) | shared equally by the owners of the jurors who voted with the verdict, remainder burned (`burn` on the token, review T1) | keep their bond |
| does not reproduce | back to the challenger | as above | each with bond left is slashed, half to the challenger |
| jury fails | back to the challenger | burned (`burn` on the token: the supply drops) | keep their bond; the claim reopens and can be challenged again |

## Caps on held funds

| Contract | Capped total | Formula |
|---|---|---|
| `NoxWorkSettlement` | `held` (escrowed payments, jury fees, deposits) | `min(cap_ceiling, cap_start * 2^years)` |
| `NoxMachineBond` | `totalBonded` | `min(bond_cap_ceiling, bond_cap_start * 2^years)` |
| `NoxChunkEscrow` | `held` (funded, delivered and disputed orders) | `min(escrow_cap_ceiling, escrow_cap_start * 2^years)` |

`years` is the number of whole 365-day years since deployment. The cap
never falls (`capAt_mono`), doubles each year up to the ceiling
(`capAt_eq`) and never exceeds the ceiling (`capAt_le_ceiling`). The
registry, the jury, the proof bounty and the shielded pool have no cap.

## Shielded pool

The pool takes no fee for itself. Each record names a fee and a tip, in
units of 10^9 wei, which `settle` sends in ETH to the `payee` bound into
the public words of the proof.
