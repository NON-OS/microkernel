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

Provable here means provable with grinding counted as work: each `2^-g`
factor holds only against a prover that spends at most about `2^g` hash
evaluations per attempt to grind; it is not an information-theoretic bound.

`ρ^{3/2}` and `√ρ` are roots of powers of two. Each condition `ε ≤ 2^-t` is
squared, and its fractions cleared, into an inequality of natural numbers
(`foldOK`, `deepOK`, `queryOK`); `(m+½)^7 = (2m+1)^7 / 2^7`. The kernel
checks each from the constants. Nothing here is floating point, and the
theorems rest on no axiom at all.

Proof format 8 (NON-OS/STARKs at a612765, `spec/format8/params.txt`; caps in
`stark8/src/stark/caps.rs`): `p` the Goldilocks prime, `k = 3`, `b = 3`,
radix 8, `q = 54`, grinding 20 in every round, `m = 64`; at most `2^22` in
the FRI domain, six folds, 1024 composition terms (constraints and
boundaries), degree 16 and `2^19` rows. `formal/scripts/check_format8.py`
holds `format8` and `format8Caps` to that file at the revision `Cargo.lock`
pins, in CI.

- `format8_provable_100`: each round at the caps gives at least 100 bits;
  `format8_fold_120` and `format8_deep_123` give the margins of the fold and
  DEEP rounds, and `format8_query_tight` shows the query round binds.
- `format8_sum_100`: the summed error at the caps, six folds, DEEP, query,
  composition (`C/|F|`) and out-of-domain (`d·n/|F|`), is at most `2^-100`;
  `format8_sum_tight` shows it does not reach `2^-101`.
- `format8_sum_all`: the same for every instance within the caps, since
  every numerator grows with the caps and no denominator depends on them.
- The query indices add nothing: each is the low bits of a 64-bit word, so
  exactly uniform (`IndexBias.mask_uniform`), and field draws reject words
  at or above `p`. Both hold in the random-oracle model, as every draw does.

`fallback_provable_100` covers the `b = 6` fallback, round by round.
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

/-- Proof format 8 constants at its caps (`spec/format8/params.txt` and
    `stark8/src/stark/caps.rs` of NON-OS/STARKs at a612765): the largest FRI
    domain, `2^22`. -/
def format8 : Params :=
  { p := goldilocks, k := 3, N := 2 ^ 22, b := 3, r := 8, q := 54,
    gFold := 20, gDeep := 20, gQ := 20, m := 64 }

/-- The `b = 6` fallback. -/
def fallback : Params :=
  { p := goldilocks, k := 3, N := 2 ^ 21, b := 6, r := 8, q := 27,
    gFold := 20, gDeep := 20, gQ := 20, m := 64 }

/-- **Format 8 gives at least 100 provable bits.** -/
theorem format8_provable_100 : Provable format8 100 := by
  refine ⟨?_, ?_, ?_⟩ <;> decide

/-- The fold and DEEP rounds give at least 120 and 123 bits. -/
theorem format8_fold_120 : foldOK format8 120 := by decide
theorem format8_deep_123 : deepOK format8 123 := by decide

/-- **The query round binds**: it does not give 101 bits. -/
theorem format8_query_tight : ¬ queryOK format8 101 := by decide

/-- **The fallback gives at least 100 provable bits.** -/
theorem fallback_provable_100 : Provable fallback 100 := by
  refine ⟨?_, ?_, ?_⟩ <;> decide

/-! ### The total error, as a sum

The total soundness error is bounded by the sum of the round errors: one
DEEP round, one fold round per FRI layer (`layers`), the query round, and
the composition (`C/|F|`) and out-of-domain (`d·n/|F|`) rounds. Each term
is a fraction of natural numbers; where `ρ^{-3/2} = 2^{3b/2}` or
`√ρ^q = 2^{-bq/2}` has an odd exponent, the half power of two is replaced by
an upper bound, `√2 ≤ 1415/1000` and `1/√2 ≤ 7072/10000` (`sqrt2_le`,
`inv_sqrt2_le`), so each term only grows. `SumOK` is `Σ aᵢ/bᵢ ≤ 2^-t`
cross-multiplied. -/

structure Rounds where
  layers : Nat
  C : Nat
  d : Nat
  n : Nat

/-- `1415/1000` is at least `√2`. -/
theorem sqrt2_le : 2 * 1000 ^ 2 ≤ 1415 ^ 2 := by decide

/-- `7072/10000` is at least `1/√2`. -/
theorem inv_sqrt2_le : 10000 ^ 2 ≤ 2 * 7072 ^ 2 := by decide

/-- An upper bound on `2^{e/2}` as a fraction. -/
def halfPowUp (e : Nat) : Nat × Nat :=
  if e % 2 = 0 then (2 ^ (e / 2), 1) else (2 ^ (e / 2) * 1415, 1000)

/-- An upper bound on `2^{-e/2}` as a fraction. -/
def halfPowDownUp (e : Nat) : Nat × Nat :=
  if e % 2 = 0 then (1, 2 ^ (e / 2)) else (7072, 2 ^ (e / 2) * 10000)

/-- The four terms, each `(numerator, denominator)`: all fold rounds, the
    DEEP round, the query round, composition with out-of-domain. -/
def terms (P : Params) (R : Rounds) : List (Nat × Nat) :=
  let u := halfPowUp (3 * P.b)
  let line := (2 * P.m + 1) ^ 7 * P.N ^ 2 * u.1
  let lineD := 2 ^ 7 * 3 * P.p ^ P.k * u.2
  let v := halfPowDownUp (P.b * P.q)
  [ (R.layers * (P.r - 1) * line, lineD * 2 ^ P.gFold),
    (line, lineD * 2 ^ P.gDeep),
    ((2 * P.m + 1) ^ P.q * v.1, (2 * P.m) ^ P.q * v.2 * 2 ^ P.gQ),
    (R.C + R.d * R.n, P.p ^ P.k) ]

/-- `Σ aᵢ/bᵢ ≤ 2^-t`, cross-multiplied: each `aᵢ` times the product of the
    other denominators (the whole product divided by `bᵢ`, exact). -/
def SumOK (ts : List (Nat × Nat)) (t : Nat) : Prop :=
  2 ^ t * (ts.map fun x => x.1 * ((ts.map Prod.snd).foldr (· * ·) 1 / x.2)).foldr (· + ·) 0 ≤
    (ts.map Prod.snd).foldr (· * ·) 1

instance (ts : List (Nat × Nat)) (t : Nat) : Decidable (SumOK ts t) := by
  unfold SumOK; infer_instance

/-- The caps of Format 8 (`caps.rs`): six fold rounds at `N = 2^22`, at most
    1024 composition terms, degree at most 16, at most `2^19` rows. -/
def format8Caps : Rounds := ⟨6, 1024, 16, 2 ^ 19⟩

/-- **Format 8 at its caps: the summed error is at most `2^-100`.** -/
theorem format8_sum_100 : SumOK (terms format8 format8Caps) 100 := by decide

/-- The sum does not reach `2^-101`: the query round binds. -/
theorem format8_sum_tight : ¬ SumOK (terms format8 format8Caps) 101 := by decide

/-- Term by term, the numerators are no larger and the denominators equal. -/
inductive NumLe : List (Nat × Nat) → List (Nat × Nat) → Prop
  | nil : NumLe [] []
  | cons {x y : Nat × Nat} {xs ys : List (Nat × Nat)} :
      x.1 ≤ y.1 ∧ x.2 = y.2 → NumLe xs ys → NumLe (x :: xs) (y :: ys)

theorem numLe_snd {ts ts' : List (Nat × Nat)} (h : NumLe ts ts') :
    ts.map Prod.snd = ts'.map Prod.snd := by
  induction h with
  | nil => rfl
  | cons hxy _ ih => simp [hxy.2, ih]

theorem numLe_sum {ts ts' : List (Nat × Nat)} (h : NumLe ts ts') (B : Nat) :
    (ts.map fun x => x.1 * (B / x.2)).foldr (· + ·) 0 ≤
      (ts'.map fun x => x.1 * (B / x.2)).foldr (· + ·) 0 := by
  induction h with
  | nil => exact Nat.le_refl 0
  | cons hxy _ ih =>
    simp only [List.map_cons, List.foldr_cons]
    rw [hxy.2]
    exact Nat.add_le_add (Nat.mul_le_mul_right _ hxy.1) ih

theorem sumOK_mono {ts ts' : List (Nat × Nat)} {t : Nat}
    (h : NumLe ts ts') (h' : SumOK ts' t) : SumOK ts t := by
  unfold SumOK at *
  rw [numLe_snd h]
  exact Nat.le_trans (Nat.mul_le_mul_left _ (numLe_sum h _)) h'

/-- **Every format 8 instance within the caps has at least 100 provable
    bits, summed over its rounds**: any FRI domain `N ≤ 2^22`, at most six
    folds, at most 1024 composition terms, degree at most 16, at most
    `2^19` rows. The denominators do not depend on these, and every
    numerator grows with them, so the caps bound every instance. -/
theorem format8_sum_all (N L C d n : Nat) (hN : N ≤ 2 ^ 22) (hL : L ≤ 6) (hC : C ≤ 1024)
    (hd : d ≤ 16) (hn : n ≤ 2 ^ 19) :
    SumOK (terms { format8 with N := N } ⟨L, C, d, n⟩) 100 := by
  apply sumOK_mono _ format8_sum_100
  have hN2 : N ^ 2 ≤ (2 ^ 22) ^ 2 := Nat.pow_le_pow_left hN 2
  simp only [terms, format8, format8Caps]
  refine NumLe.cons ⟨?_, rfl⟩ (NumLe.cons ⟨?_, rfl⟩
    (NumLe.cons ⟨Nat.le_refl _, rfl⟩ (NumLe.cons ⟨?_, rfl⟩ NumLe.nil)))
  · exact Nat.mul_le_mul (Nat.mul_le_mul_right _ hL)
      (Nat.mul_le_mul_right _ (Nat.mul_le_mul_left _ hN2))
  · exact Nat.mul_le_mul_right _ (Nat.mul_le_mul_left _ hN2)
  · exact Nat.add_le_add hC (Nat.mul_le_mul hd hn)

end Formal.Stark.Soundness
