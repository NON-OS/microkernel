# The three-staker slash check and the solver

`check_slash_three_covered` (`nox/vyper/symbolic/test/BondReward.t.sol`)
has no solver pass; `nox/vyper/docs/verification.md` names its carriers.
Four sound changes to its query were tried on 2026-12-14, each on the
refined query halmos 0.3.3 dumps (`--dump-smt-queries`) for the path that
reaches the assert, with z3 4.12.6 (integer and default bit-vector modes)
and yices 2.6.4. None answered within 60 s (the first two within 120 s):

| Change | Why it is sound |
|---|---|
| the pot written back as `ACC * (c - (c >> 1))` at 256 bits | equal to the normalized form modulo 2^256 |
| the same subtraction made at 64 bits, then widened | `c >> 1` is at most `c`, so it never wraps |
| `per_bond` replaced by a fresh word everywhere | a generalization: a model of the query is a model of the general one |
| the above, with `(a + b) * p = a * p + b * p` asserted | distributivity holds of bit-vector words |

So the obstacle is not the wrapping pot alone: with the pot gone, the
solvers still do not decide the sum of two floor divisions of 256-bit
products against the ceiling of their sum. Nothing sound short of
proving that step by hand inside the query remains, and that would no
longer be a solver pass.

Decision: the check stays carried by `check_slash_three_accounted` in CI
and by `Reward.distribute`, `Reward.leave` and `Reward.pending_le_owed`,
pending acceptance of those carriers by the deployer.
