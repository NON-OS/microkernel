# Economics

Status: DESIGNED. This page sets out where NOX flows, what each actor gains
and risks, and the arithmetic behind the claims made in THREAT-MODEL. No
number on this page is a forecast of price or demand.

## Principles

- **No emission.** No contract mints. Every NOX paid out was paid in.
- **Rewards only for verified work.** Pools pay only jury seats on the
  winning side, and creators whose listings generated fees. The slash share
  pays bonded machines that are themselves exposed to slashing.
- **The bond is a licence, not a yield product.** Holding a bond earns
  nothing except a share of other machines' proven lying.

## Flows

| Payment | Payer | Receiver | Fee? |
|---|---|---|---|
| Paid install | buyer | listing payout | yes |
| Escrowed purchase | buyer | payout, or refunded to buyer | yes when paid out |
| Pay-per-use | channel payer | payee | yes on each settle |
| Bounty | poster | winning claimant | yes |
| Jury fee | disputer or poster | majority jurors | no |
| Challenge stake | challenger | payout if the score holds | no |
| Slash | the slashed machine | ½ prover, ½ other bonds | no |

## The fee

`feeBps` can never exceed 1000. Within that cap, the timelock sets it. Each
fee splits as follows:
- **10% to the treasury.** The treasury is fixed at deployment as the
  the NoxTreasury of the project, `0x056cD20Fb4ec1f5A4b14eD227ba1908D4340734c`, which
  routes into the reward pool (`abi/NOX_CONTRACTS.md`).
- **20% to the creator pool.**
- **70% to the work pool.**

The creator and work pools are per 7-day epoch. A pool is claimable once its
epoch has ended, in proportion to weight:
- creator weight is the fee paid on the listings of a payout address;
- work weight is the number of seats a machine owner sat on the winning side
  of.

An epoch with no weight leaves its pool unclaimable. Rolling it forward is a
v2 question, because rolling forward weakens the simple proof of I7.

## Wash trading

A farm buys its own listing for price `p` with fee `f = p × feeBps`. It pays
`f`. In return it gets the payout `p − f` (its own money) and at most a
fraction of the creator pool equal to its weight share. The best case is
that it is the only creator in the epoch, which yields `0.2 f`.

**Net result: at least `−0.8 f` per wash purchase.** Free installs have no
weight. A device farm earns nothing it did not pay for.

## Jury capture cost

An attacker holding a fraction `q` of the active bond captures a seat with
probability ≈ `q` per draw. Successive draws are not independent, because
seats cannot repeat, which raises the odds slightly at small sizes.

The probability that they hold at least 3 of 5 seats:

| q | ≈ P(capture) |
|---|---|
| 0.10 | 0.009 |
| 0.20 | 0.058 |
| 0.33 | 0.21 |
| 0.50 | 0.50 |

The cost of a capture is the bond needed to reach `q`. A captured jury can:
- fail an honest machine, which slashes it and pays the attacker half as
  prover;
- pass a dishonest one.

Version 1 therefore needs a total active bond large enough that `q = 0.2`
costs more than the largest single bond that can be slashed plus the largest
escrow open at once. The guarded-launch caps (GOVERNANCE) keep the value
that can be exposed below that line until the bond grows.

## Slash share

Half of a slashed bond is spread over the remaining active bond. A machine
holding fraction `w` of the bond gains `0.5 × w × b` when a bond `b` is
slashed.

Collusion to slash an honest machine, through a captured jury, pays the
colluders both the prover half and their share of the other half. The
capture table above is therefore the bound that matters.

## Open choices, recorded rather than taken

- Whether minority jurors should lose part of their seat lock. That would
  raise the cost of a dishonest vote, but would also punish an honest
  divergence caused by nondeterminism outside deterministic mode.
- Whether unclaimed epochs should roll forward.
- Whether the honest half of a slash should go to the treasury instead.
  This is raised for the lawyers as LEGAL-QUESTIONS S2.
