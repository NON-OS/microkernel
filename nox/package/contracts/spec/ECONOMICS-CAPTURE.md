# Economics: wash trading, jury capture and slash shares

This page covers what wash trading recovers, what a jury capture costs and
how likely it is, and how a slashed bond is shared.

## Wash trading

A machine that buys its own paid listing for price `p` pays fee `f`, gets
back `p - f` as payout and at most the whole creator pool share of its fee,
`0.2 f`. Each wash purchase loses at least `0.8 f`
(`test_washBuyingRecoversAtMostAFifthOfTheFee`).

## Jury capture

An attacker needs 3 of the 5 seats of a panel. Seats go to distinct machines
drawn by warmed bond, so it needs share `q` of warmed bond, which means
locking `q / (1 - q)` times the honest bond for at least the 7-day warm-up
plus the 21-day exit, on at least 3 enrolled machines, and 6 to also win
an appeal panel, which excludes the first five.

With bond spread over many machines, the chance of 3 or more seats on one
panel is the binomial tail: 0.009 at `q` = 0.10, 0.058 at 0.20, 0.205 at
0.33 and 0.5 at 0.50
(`python3 -c "from math import comb; [print(q, round(sum(comb(5,k)*q**k*(1-q)**(5-k) for k in (3,4,5)),3)) for q in (0.1,0.2,0.33,0.5)]"`).

`python3 tools/capture_sim.py` draws as NoxJury does (64 tries, distinct
machines, the appeal excluding the first five) against 100 honest machines
of one `minBond` each, 100,000 trials per row, seed 1. These inputs are
chosen to show the shape of the curve. It prints rows for 3, 6 and 20
attacker machines; this table is a subset, and
`python3 tools/capture_sim.py --check` fails if a row differs from the run.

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

A captured first panel that an appeal reverses charges each of
the majority of attacker jurors its seat, paid to the first panel minority
(`test_aReversalRefundsTheAppellantAndChargesTheFirstMajority`). An
appeal that upholds a correct verdict costs the appellant `5 * seatLock`.

A captured verdict against an honest seller slashes it: the attacker, as
prover, takes half the bond and shares the other half by bond. A captured
verdict for a dishonest seller keeps an escrowed price that should have
been refunded. Capture is unprofitable while the bond needed for `q` = 0.33
over 6 machines costs more than the largest bond plus the largest escrow
open at once; the bond and settlement caps bound the second term.

## Slash share and forfeits

Half of a slashed bond is spread over the remaining active bond: a machine
holding fraction `w` of it gains `0.5 * w * b` when bond `b` is slashed.
A juror whose honest result differs from the final verdict forfeits its
seat like any other minority juror; the contract cannot tell the two apart.
