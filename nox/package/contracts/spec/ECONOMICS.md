# Economics

Status: DESIGNED, with the arithmetic checked by tests or by the simulation
named beside it. This page sets out why each flow is paid in NOX, where NOX
is held, what the team receives, and what an attack costs. No number on
this page is a forecast of price, demand or volume. Numbers marked
SIMULATION INPUT were chosen to show the shape of a curve, nothing more.

## Principles

- **No emission.** No contract mints or burns. Every NOX paid out was paid
  in (I3, `invariant_noMint`).
- **Rewards only for verified work.** Pools pay jury seats on the winning
  side and creators whose listings paid fees. The slash share and seat
  forfeits pay bonded machines, which are themselves exposed to both.
- **The bond is a licence, not a yield product.** It earns nothing except
  a share of other machines' proven lying.

## Why each flow is paid in NOX

| Flow | Why NOX and not another asset |
|---|---|
| Machine bond | A slash pays the harmed party (half to the prover) in the same token it paid in, with no price oracle between the two |
| Paid install, escrow, pay-per-use | The meter, the wallet and the Agora price in one unit, and one token means one fee exemption and one transfer rule to check (I2) |
| Bounty reward | Held by the same contract that pays the jury, so a lapse or a failed jury refunds whole |
| Jury fee, challenge and anchor stake, appeal deposit | Paid by the disputer and paid out to jurors whose seats are bond, so cost and reward are in the unit that can be forfeited |

## Why an ERC-20, and why NOX

The contracts move value only through an ERC-20 `transferFrom` and
`transfer`, each checked for the amount that arrived (`lib/NoxFlow.sol`).
That choice, against the alternatives:

- **Against ETH.** Paying in ETH needs payable entry points and a value
  `call` to pay out, which hands control to the recipient mid-call. An
  ERC-20 pull moves an exact amount the payer approved, the contract never
  sends value with a call, and `tools/pull_only.py` holds every way out to
  `withdrawCredit` and `claimPool` (I4). NOX makes no recipient callback.
- **Against a stablecoin.** A stablecoin would hold the value of a bond steady,
  but its issuer can freeze any address, and it ties the work market to
  money the project has no part in. The Safe of NOX can also freeze and
  upgrade (THREAT-MODEL X15), so this is not a gain in safety from
  freezes; it is one governance surface instead of two.
- **For NOX.** Bonds, prices, fees, stakes and deposits are one unit, so a
  slash or a forfeit pays the harmed side in what it paid, with no price
  oracle between them (an oracle would be one more thing to attack). Every
  NOX the work market holds (the table below) is NOX taken out of
  circulation while it is held; that is the demand the market makes, and
  nothing here forecasts its size.

What the choice costs, stated plainly:

- **Price moves the bond.** A bond is a number of NOX, so what it costs in
  any other money moves with the price of NOX, and with it the cost of jury
  capture in that money. `minBond` and the caps are timelock parameters for
  this reason; the timelock 7-day delay applies to them like any other.
- **Fee exemption is required.** V3_1 charges a fee between non-exempt
  addresses; every pull refuses an amount that arrives short, so the token
  Safe must exempt all five contracts before they work (DEPLOY.md step 4).
- **The token can be paused, blacklisted or upgraded** by its Safe, and
  nothing in these contracts can prevent it (THREAT-MODEL X15).

## Where NOX is held

Each line is a formula of what the contracts hold, not an estimate of how
much there will be.

| Held | Amount | For how long |
|---|---|---|
| Machine bonds | at least `minBond` per machine | while active, plus 21 days after `requestExit` |
| Warming bond | every new bond and top-up | 7 days before it weighs in the draw |
| Escrow | the price | up to the 3-day delivery window, or until a final verdict |
| Channels | the deposit | until expiry plus a 1-day grace |
| Bounties | reward plus jury fee | until judged or lapsed |
| Anchor stakes, challenges | stake plus jury fee | the 7-day window, or until a verdict |
| Appeal deposits | `5 × seatLock` | until the appeal panel resolves |

`seatLock` is `minBond / 10` and is locked out of the bond, not paid in.

## What the team receives

The treasury share is 10% of every fee. The fee is at most 1000 bps, so
the treasury receives at most 1% of fee-bearing volume; at a fee of 500
bps, 0.5%. The treasury also receives rounding dust from fee splits and
stakes, and the other half of a slash when no machine is left to share it.
That is all: no contract pays the team anything else, no allocation is
minted, and the treasury can move nothing out of these contracts that was
not credited to it. The treasury address is fixed at deployment
(`NOX_TREASURY`, spec/DEPLOY.md).

## The fee

`feeBps` can never exceed 1000. Within that cap the timelock sets it, after
its 7-day delay. Each fee splits 10% treasury, 20% creator pool and 70%
work pool, exactly (`check_feePartsSumExactlyToTheFee`, halmos). The
creator and work pools are per 7-day epoch and claimable once it ends, in
proportion to weight: creator weight is fee paid on a payout address
listings; work weight is seats sat on the winning side. An epoch with no
weight leaves its pool unclaimable.

## Wash trading

A farm buys its own listing for price `p` and pays fee `f`. It gets back
the payout `p − f` (its own money) and at most its weight share of the
creator pool, `0.2 f` if it is the only creator in the epoch. Net: at
least `−0.8 f` per wash purchase (`test_washBuyingRecoversAtMostAFifthOfTheFee`).

## Jury capture

An attacker needs 3 of the 5 seats of a panel. Seats go to distinct machines,
drawn by warmed bond, so the attacker needs:
- **bond**: to hold share `q` of warmed bond against honest bond `B`, it
  locks `q / (1 − q) × B`, which must warm 7 days and cannot leave until 21
  days after exit: at least 28 days of lock-up;
- **machines**: at least 3 enrolled TPMs, each its own `minBond`; to also
  win the appeal panel, which excludes the first panel five, at least 6.

With bond split over many machines, the chance of 3 or more seats on one
panel is the binomial tail: 0.009 at `q` = 0.10, 0.058 at 0.20, 0.21 at
0.33, 0.50 at 0.50. Splitting over few machines lowers it, and an appeal
lowers it far more. `tools/capture_sim.py` draws as NoxJury does (64
tries, distinct machines, the appeal excluding the first five), with these
SIMULATION INPUTS: 100 honest machines of 1 `minBond` each, 100,000 trials
per row, seed 1.

| q | attacker machines | first panel | first panel and appeal |
|---:|---:|---:|---:|
| 0.10 | 3 | 0.0026 | 0.0000 |
| 0.10 | 20 | 0.0079 | 0.0000 |
| 0.20 | 6 | 0.0369 | 0.0001 |
| 0.20 | 20 | 0.0528 | 0.0018 |
| 0.33 | 6 | 0.1483 | 0.0025 |
| 0.33 | 20 | 0.1902 | 0.0272 |
| 0.50 | 3 | 0.2598 | 0.0000 |
| 0.50 | 6 | 0.4101 | 0.0265 |
| 0.50 | 20 | 0.4807 | 0.1904 |

Run on the commit that adds this page and the script (parent a later change),
on x86_64 (Intel Xeon @ 2.10GHz) with Python 3: `python3
tools/capture_sim.py`, which prints every row for k = 3, 6 and 20 and
gives the same numbers on every run.

**What a failed capture costs.** A captured first panel that an appeal
reverses charges each of the majority of the attacker jurors its seat lock,
`minBond / 10`, paid to the first panel honest minority
(`test_aReversalRefundsTheAppellantAndChargesTheFirstMajority`). An
the juror of attacker outvoted on any panel forfeits the same. An appeal that
upholds a true verdict costs the appellant `5 × seatLock`.

**What a success pays.** A captured verdict against an honest seller
slashes it: the attacker, as prover, takes half its bond and shares the
other half by bond. A captured verdict for a dishonest seller keeps an
escrow price it should have refunded.

Version 1 therefore needs total warmed bond large enough that the bond for
`q` = 0.33 over 6 or more machines costs more than the largest single bond
plus the largest escrow open at once. The guarded-launch caps (GOVERNANCE)
keep exposed value below that line until the bond grows.

## Slash share

Half of a slashed bond is spread over the remaining active bond; a machine
holding fraction `w` gains `0.5 × w × b` when bond `b` is slashed.
Collusion to slash an honest machine through a captured jury pays the
colluders both halves' worth, so the capture table above is the bound that
matters.

## Open choices, recorded rather than taken

- A juror that diverges honestly, from nondeterminism outside deterministic
  mode, now forfeits its seat lock as a dishonest one does. Whether a
  divergence band should be excused is a v2 question.
- Whether unclaimed epochs should roll forward; doing so weakens I7
  simple proof.
- Whether the honest half of a slash should go to the treasury instead
  (LEGAL-QUESTIONS S2).
