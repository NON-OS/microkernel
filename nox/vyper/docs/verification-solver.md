# Verification: the integer solver

This page covers the halmos checks that run under the integer solver.

## The integer solver

The split bounds and the slash coverage checks multiply and divide 256-bit
words. On the default solver of halmos each times out; bitwuzla, run by
hand, passed the team and creators bounds and gave no result on the
others. Read as integers the same claims are linear, or nearly so.
`nox/vyper/tools/halmos_solver.sh` is the solver command of these checks. halmos
first asks about a path with multiplication and division left as unknown
functions; that question goes to yices, as by default. When the answer
needs them halmos asks again with both defined, and that question goes to
z3 with its integer solver for bit-vectors (`smt.bv.solver=2`). Both
binaries are the ones halmos 0.3.3 pins (z3 4.12.6, yices 2.6.4). The four
checks pass in under a second each.

A solver that answered unsat to everything would pass them too, so
`nox/vyper/tools/run_halmos.sh` also runs two controls, false claims on the same
bytecode under the same solver command:

| Control | False claim | Required |
|---|---|---|
| `control_split_work_bound` | the work part is at most 1.4 wei over half the fee (it reaches 1.5, as at amount 30) | `[FAIL]` with a counterexample |
| `control_slash_two_strict` | the share of the survivor is strictly under the reserve | not proved: `[FAIL]` or `[TIMEOUT]` |

On the slash harness, the integer solver proves a true claim but builds no
model for a false one: it answers unknown, which halmos prints as a
timeout. So the second control shows the claim is not proved, and gives
no counterexample.

`check_slash_three_covered` (three stakers, one slashed, both survivors
together within the reserve) has no recorded pass on any solver. The
rounding is not the obstacle: the same claim, stated over 64-bit inputs
with the pot written as `ACC * (c - c / 2)`, is unsat in under a second
on the integer solver of z3. halmos instead normalizes the pot to
`ACC * c + (2**256 - ACC) * (c / 2)`, a subtraction that wraps at 256
bits, and on that form the goal alone times out on z3 (both modes),
cvc5 (both modes) and bitwuzla. A hint stating the two forms equal does
not help either; the integer mode of z3 4.12 fails to validate its own
model on that hint. It is run by hand, from `nox/vyper/symbolic`:

```sh
halmos --function check_slash_three_covered --solver-command ../tools/halmos_solver.sh --solver-timeout-assertion 0
```

The sound query changes tried, and why none is a pass, are in
`nox/vyper/docs/verification-slash-three.md`.

It is carried by a CI check on the same bytecode and by named Lean
theorems. The four checks named above keep their carriers as well, so none of
them rests on the integer solver alone:

| Check | CI check | Lean theorems |
|---|---|---|
| `check_split_team` | `check_split_is_lean_parts` | `team_bounds` |
| `check_split_creators` | `check_split_is_lean_parts` | `creators_bounds` |
| `check_split_work` | `check_split_is_lean_parts` | `work_bounds` |
| `check_slash_two_covered` | `check_slash_two_accounted` | `Reward.distribute`, `Reward.leave`, `Reward.pending_le_owed` |
| `check_slash_three_covered` | `check_slash_three_accounted` | `Reward.distribute`, `Reward.leave`, `Reward.pending_le_owed` |

For the split, the CI check proves the bytecode computes exactly the
`parts` of `Fee.lean`, so the Lean bounds hold of the bytecode. For a
slash, the CI check proves every token is a bond, credit, reserve or
carry; `distribute` keeps the reserve covering what is owed when the
slashed stake is shared out, `leave` keeps it when the slashed staker
goes, and `pending_le_owed` bounds what each survivor can claim; the
fuzzed bond suites run the same claim on the bytecode.
`tests/test_carried_checks.py` fails when a check leaves CI without a
carrier, when one of the four leaves the integer solver run or its
controls go, or when a carrier theorem is lost or rests on an axiom
beyond `propext`, `Quot.sound` and `Classical.choice`.
