# Invariants

Status: DESIGNED. Each invariant names the test that holds it. Every test is
TO BUILD under `contracts/nox-work/test/invariant/`, run by forge stateful
fuzzer, with handlers that call every external function, including a
handler that warps time.

## Conservation

- **I1 Bond solvency.** `NOX.balanceOf(bond)` = Σ machine bonds + Σ
  credits + unassigned reward dust. Neither side can drift.
- **I2 Settlement solvency.** `NOX.balanceOf(settlement)` = Σ credits +
  Σ open channel balances (`deposited − settled`) + Σ escrowed order prices
  + Σ open bounty pots + Σ unclaimed pool balances + Σ held dispute
  deposits.
- **I3 No mint.** Neither contract can raise the NOX total supply, and
  neither ever holds more NOX than was transferred in.
- **I4 Pull only.** NOX leaves a contract only through `withdrawCredit`,
  `withdrawBond` (by way of credit) or `claimPool`. Each one sends at most
  the recorded balance of the caller, then zeroes it.

## Fees

- **I5 Fee cap.** For every payment, `fee ≤ amount × 1000 / 10000`. The
  treasury, creator and work parts sum exactly to the fee.
- **I6 Fee change.** `feeBps` changes only through a call from the
  timelock address.
- **I7 Pool exhaustion.** For every epoch and pool, Σ claimed ≤ pool
  amount, and no weight holder claims twice.

## Bonds

- **I8 Lock bound.** For every machine, `locked ≤ bond`.
- **I9 Exit.** No withdrawal happens before `exitAt` or while `locked > 0`.
  `exitAt − request time` = 21 days exactly.
- **I10 Slash once.** A machine is slashed at most once. After a slash its
  bond, weight and locks are zero, and its ekHash cannot register again.
- **I11 Draw weight.** The sum in the draw tree equals Σ bonds of machines
  that are active and not exiting. The partial sums of every node agree with a
  naive recomputation.
- **I12 One TPM.** No two machines share an ekHash.

## Channels

- **I13 Monotone settle.** `settled(c)` never decreases and never exceeds
  `deposited(c)`. After `closed(c)` neither changes.
- **I14 Voucher authority.** Only a signature by the channel payer moves
  `settled`.

## Juries

- **I15 Five distinct jurors**, none excluded, each with `seatLock` locked
  until resolve.
- **I16 Verdict determinism.** The outcome is a pure function of the
  revealed votes. A revealed vote equals its commit.

## Guard

- **I17 Guardian powerlessness.** No call by the guardian changes any
  balance, credit, bond or lock. Pausing never blocks `withdrawCredit`,
  `withdrawBond`, `settle`, `close`, `confirm`, `collect`, `lapseBounty`,
  `resolve` or `claimPool`.
- **I18 Caps.** No inflow raises held funds above the cap in force when it
  happens.

## Symbolic properties

Each of these is TO BUILD with halmos, or with the symbolic execution of the forge if
halmos cannot be installed:
- the quote parser rejects every input that does not have the layout in
  `TPM-QUOTE.md`;
- the fee split is exact for every amount and every fee in bps;
- the Fenwick prefix search returns the index whose cumulative range
  contains the target, for every tree of up to 8 leaves;
- the equivocation predicate is true exactly when kind, subject and seq are
  equal and the bodies differ.
