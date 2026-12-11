/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Format 8 zero-knowledge masks (NON-OS/STARKs `stark8/src/stark/zk.rs`,
`docs/21-format8-zk-wire.md` §5), the two lemmas of the simulator that are
pure algebra.

L3, the FRI mask: the prover commits FRI to `D + G` with `G` uniform over
the polynomials of degree below `n`. Over any finite additive group,
translating a uniform element gives a uniform element, so whatever FRI
reveals about `D + G` is distributed as it is for a uniform polynomial,
whatever `D` is: the simulator runs honest FRI on a uniform one.

L2(a), the chunk masks: the quotient `H = Σ_j X^(j s) H_j` is committed as
chunks `H'_j = H_j + X^s ρ_j − ρ_(j−1)`, with `ρ_(−1) = 0` and no mask on
the last chunk. The masks telescope, so the chunks still sum to `H`, and
each chunk keeps degree below `n` when `s + q < n`.
-/

import Mathlib.Probability.Distributions.Uniform
import Mathlib.Algebra.Polynomial.Degree.Defs
import Mathlib.Algebra.BigOperators.Intervals

open Polynomial

namespace NonosExtraction.Zk

/-! ### L3: a uniform translate is uniform -/

/-- **L3.** Adding any `D` to a uniform element of a finite additive group
    gives a uniform element. -/
theorem uniform_translate {V : Type*} [AddCommGroup V] [Fintype V] [Nonempty V]
    [DecidableEq V] (D : V) :
    (PMF.uniformOfFintype V).map (fun G => D + G) = PMF.uniformOfFintype V := by
  ext y
  rw [PMF.map_apply]
  have e : ∀ a : V, (y = D + a) ↔ (a = y - D) := fun a => by
    constructor <;> intro h <;> subst h <;> abel
  simp only [e]
  rw [tsum_ite_eq]
  simp [PMF.uniformOfFintype_apply]

/-- **L3, as the simulator uses it.** Any view computed from `D + G`, for
    `G` uniform, has the distribution of the same view of a uniform `G`. -/
theorem view_of_translate {V β : Type*} [AddCommGroup V] [Fintype V] [Nonempty V]
    [DecidableEq V] (D : V) (view : V → β) :
    (PMF.uniformOfFintype V).map (fun G => view (D + G)) =
      (PMF.uniformOfFintype V).map view := by
  conv_rhs => rw [← uniform_translate D]
  rw [PMF.map_comp]
  rfl

/-! ### L2(a): the chunk masks telescope -/

variable {F : Type*} [CommRing F]

/-- The mask a chunk subtracts: the one before it, zero for the first. -/
noncomputable def prev (ρ : ℕ → F[X]) (j : ℕ) : F[X] := if j = 0 then 0 else ρ (j - 1)

theorem masks_telescope (s : ℕ) (ρ : ℕ → F[X]) : ∀ m : ℕ,
    ∑ j ∈ Finset.range (m + 1), X ^ (j * s) * (X ^ s * ρ j - prev ρ j) =
      X ^ ((m + 1) * s) * ρ m
  | 0 => by simp [prev]
  | m + 1 => by
    rw [Finset.sum_range_succ, masks_telescope s ρ m]
    simp only [prev, Nat.add_one_ne_zero, if_false, Nat.add_sub_cancel]
    rw [mul_sub, mul_comm (X ^ ((m + 1) * s)) (ρ m)]
    have : X ^ ((m + 1) * s) * (X ^ s * ρ (m + 1)) = X ^ ((m + 1 + 1) * s) * ρ (m + 1) := by
      rw [← mul_assoc, ← pow_add]; congr 2; ring
    rw [this]; ring

/-- **L2(a).** With the last chunk unmasked (`ρ (k − 1) = 0`), the masked
    chunks sum to the quotient exactly. -/
theorem chunks_sum (s k : ℕ) (H ρ : ℕ → F[X]) (hk : 0 < k) (hlast : ρ (k - 1) = 0) :
    ∑ j ∈ Finset.range k, X ^ (j * s) * (H j + X ^ s * ρ j - prev ρ j) =
      ∑ j ∈ Finset.range k, X ^ (j * s) * H j := by
  have e : ∀ j, X ^ (j * s) * (H j + X ^ s * ρ j - prev ρ j) =
      X ^ (j * s) * H j + X ^ (j * s) * (X ^ s * ρ j - prev ρ j) := fun j => by ring
  simp only [e, Finset.sum_add_distrib]
  obtain ⟨m, rfl⟩ : ∃ m, k = m + 1 := ⟨k - 1, by omega⟩
  rw [masks_telescope s ρ m]
  simp only [Nat.add_sub_cancel] at hlast
  simp [hlast]

/-- **L2(a), degrees.** A chunk of degree below `s`, masked by polynomials
    of degree at most `q`, stays below `n` when `s + q < n`. -/
theorem chunk_degree (s q n : ℕ) (Hj ρj ρp : F[X]) (hH : Hj.degree < (s : WithBot ℕ))
    (hρ : ρj.degree ≤ (q : WithBot ℕ)) (hp : ρp.degree ≤ (q : WithBot ℕ)) (hn : s + q < n) :
    (Hj + X ^ s * ρj - ρp).degree < (n : WithBot ℕ) := by
  have h1 : (X ^ s * ρj).degree < (n : WithBot ℕ) := by
    calc (X ^ s * ρj).degree ≤ (X ^ s : F[X]).degree + ρj.degree := degree_mul_le _ _
      _ ≤ s + q := add_le_add (degree_X_pow_le s) hρ
      _ < n := by exact_mod_cast hn
  have h2 : Hj.degree < (n : WithBot ℕ) := lt_of_lt_of_le hH (by exact_mod_cast (by omega : s ≤ n))
  have h3 : ρp.degree < (n : WithBot ℕ) := lt_of_le_of_lt hp (by exact_mod_cast (by omega : q < n))
  exact lt_of_le_of_lt (degree_sub_le _ _) (max_lt (lt_of_le_of_lt (degree_add_le _ _)
    (max_lt h2 h1)) h3)

set_option linter.hashCommand false

#print axioms NonosExtraction.Zk.uniform_translate
#print axioms NonosExtraction.Zk.view_of_translate
#print axioms NonosExtraction.Zk.masks_telescope
#print axioms NonosExtraction.Zk.chunks_sum
#print axioms NonosExtraction.Zk.chunk_degree

end NonosExtraction.Zk
