/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The provable soundness of a STARK parameter set, round by round, as the
`stark_params` calculator of NON-OS/STARKs computes it (`src/rounds.rs`,
commit d4b9a61): ethSTARK v1.2 Theorem 5, with the BCIKS20 Johnson-regime
line bound. Provable bits are the minimum over the rounds, so the claim
"at least `t` provable bits" is the conjunction of one inequality per round.

With `|F| = p^k`, rate `ρ = 2^-b`, FRI domain `N`, Johnson parameter `m`,
fold radix `r`, `q` queries and grinding `g_fold`, `g_deep`, `g_q`:

- line:  `ε_line = (m+½)^7 · N² / (3 · ρ^{3/2} · |F|)`
- fold:  `ε = (r−1) · ε_line / 2^g_fold`
- DEEP:  `ε = ε_line / 2^g_deep`
- query: `ε = (√ρ · (1 + 1/(2m)))^q / 2^g_q`

`ρ^{3/2}` and `√ρ` are roots of powers of two. Each condition `ε ≤ 2^-t` is
squared, and its fractions cleared, into an inequality of natural numbers
(`foldOK`, `deepOK`, `queryOK`); `(m+½)^7 = (2m+1)^7 / 2^7`. The kernel
checks each from the constants. Nothing here is floating point, and the
theorems rest on no axiom at all.

`format8_provable_100`: proof format 8 candidate constants (`p` the
Goldilocks prime, `k = 3`, `N = 2^18`, `b = 3`, radix 8, `q = 54`, grinding
20 everywhere, `m = 64`) give at least 100 provable bits in every round,
and `format8_query_tight` shows the query round is the one that binds (it
gives less than 101). `fallback_provable_100` does the same for the `b = 6`
fallback. The composition (`C/|F|`) and out-of-domain (`d·n/|F|`) rounds
are not stated here.
-/

set_option exponentiation.threshold 1024

namespace Formal.Stark.Soundness

structure Params where
  p : Nat
  k : Nat
  N : Nat
  b : Nat
  r : Nat
  q : Nat
  gFold : Nat
  gDeep : Nat
  gQ : Nat
  m : Nat

/-- The error of the fold round is at most `2^-t`: `(r−1) · ε_line ≤ 2^(g_fold − t)`,
    squared. `ε_line² = (2m+1)^14 · N^4 · 2^(3b) / (2^14 · 9 · p^(2k))`. -/
def foldOK (P : Params) (t : Nat) : Prop :=
  (P.r - 1) ^ 2 * (2 * P.m + 1) ^ 14 * P.N ^ 4 * 2 ^ (3 * P.b) * 2 ^ (2 * t) ≤
    2 ^ 14 * 9 * P.p ^ (2 * P.k) * 2 ^ (2 * P.gFold)

/-- The error of the DEEP round is at most `2^-t`, squared. -/
def deepOK (P : Params) (t : Nat) : Prop :=
  (2 * P.m + 1) ^ 14 * P.N ^ 4 * 2 ^ (3 * P.b) * 2 ^ (2 * t) ≤
    2 ^ 14 * 9 * P.p ^ (2 * P.k) * 2 ^ (2 * P.gDeep)

/-- The error of the query round is at most `2^-t`:
    `((2m+1)/(2m))^q · 2^(−bq/2) · 2^(−g_q) ≤ 2^-t`, squared. -/
def queryOK (P : Params) (t : Nat) : Prop :=
  (2 * P.m + 1) ^ (2 * P.q) * 2 ^ (2 * t) ≤ (2 * P.m) ^ (2 * P.q) * 2 ^ (P.b * P.q) * 2 ^ (2 * P.gQ)

/-- At least `t` provable bits: the error of every round is at most `2^-t`. -/
def Provable (P : Params) (t : Nat) : Prop := foldOK P t ∧ deepOK P t ∧ queryOK P t

instance (P : Params) (t : Nat) : Decidable (foldOK P t) := by unfold foldOK; infer_instance
instance (P : Params) (t : Nat) : Decidable (deepOK P t) := by unfold deepOK; infer_instance
instance (P : Params) (t : Nat) : Decidable (queryOK P t) := by unfold queryOK; infer_instance

/-- The Goldilocks prime, `2^64 − 2^32 + 1`. -/
def goldilocks : Nat := 2 ^ 64 - 2 ^ 32 + 1

/-- The candidate constants of Proof format 8. -/
def format8 : Params :=
  { p := goldilocks, k := 3, N := 2 ^ 18, b := 3, r := 8, q := 54,
    gFold := 20, gDeep := 20, gQ := 20, m := 64 }

/-- The `b = 6` fallback. -/
def fallback : Params :=
  { p := goldilocks, k := 3, N := 2 ^ 21, b := 6, r := 8, q := 27,
    gFold := 20, gDeep := 20, gQ := 20, m := 64 }

/-- **Format 8 gives at least 100 provable bits.** -/
theorem format8_provable_100 : Provable format8 100 := by
  refine ⟨?_, ?_, ?_⟩ <;> decide

/-- The fold and DEEP rounds give at least 128 and 131 bits. -/
theorem format8_fold_128 : foldOK format8 128 := by decide
theorem format8_deep_131 : deepOK format8 131 := by decide

/-- **The query round binds**: it does not give 101 bits. -/
theorem format8_query_tight : ¬ queryOK format8 101 := by decide

/-- **The fallback gives at least 100 provable bits.** -/
theorem fallback_provable_100 : Provable fallback 100 := by
  refine ⟨?_, ?_, ?_⟩ <;> decide

end Formal.Stark.Soundness
