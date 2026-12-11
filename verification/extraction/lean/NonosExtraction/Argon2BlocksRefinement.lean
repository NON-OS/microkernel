/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How many memory blocks Argon2 fills, on the extracted code of
`src/crypto/util/argon2/params.rs`.

RFC 9106 section 3.2 rounds the memory size m down to m', a multiple of 4p,
so each of the p lanes splits into four equal slices. The kernel bounds the
parameters: 1 to 16 lanes, 1 to 16 passes, and between 8p KiB and 64 MiB of
memory. The theorems: `blocks` refuses any parameters outside those bounds,
and for any inside them gives m', a multiple of 4p, no more than m and at
least 8p, so every slice holds at least two blocks.
-/

import NonosExtraction.ModCryptoUtilArgon2Params.Funs

open Aeneas Aeneas.Std Result
open nonos_m_crypto_util_argon2_params

set_option linter.hashCommand false

namespace NonosExtraction.Argon2Blocks

/-- The parameter bounds `blocks` enforces. -/
def Valid (p t m : Nat) : Prop :=
  1 ≤ p ∧ p ≤ 16 ∧ 1 ≤ t ∧ t ≤ 16 ∧ 8 * p ≤ m ∧ m ≤ 65536

private theorem max32 : UScalar.max .U32 = 4294967295 := by
  rw [UScalar.max_UScalarTy_U32_eq, U32.max_eq]

private theorem mul (x y : Std.U32) (h : x.val * y.val ≤ 4294967295) :
    ∃ r, x * y = ok r ∧ r.val = x.val * y.val := by
  obtain ⟨r, hr, hv⟩ := WP.spec_imp_exists (UScalar.mul_spec (x := x) (y := y) (by rw [max32]; exact h))
  exact ⟨r, hr, hv⟩

private theorem max_m : crypto.util.argon2.params.MAX_M_KIB = ok 65536#u32 := by
  unfold crypto.util.argon2.params.MAX_M_KIB
  obtain ⟨r, hr, hv⟩ := mul 64#u32 1024#u32 (by decide)
  rw [hr]; congr 1; apply UScalar.eq_of_val_eq; rw [hv]; rfl

/-- The check `blocks` makes, as the extracted code computes it. -/
private theorem check (s : crypto.util.argon2.params.Params) (hp : s.p.val ≤ 16) :
    ∃ e, (8#u32 * s.p) = ok e ∧ e.val = 8 * s.p.val :=
  mul 8#u32 s.p (by simp; omega)

/-- **Valid parameters give m', a multiple of 4p between 8p and m.** -/
theorem blocks_rounds (s : crypto.util.argon2.params.Params)
    (hv : Valid s.p.val s.t.val s.m_kib.val) :
    ∃ n, crypto.util.argon2.params.Params.blocks s = ok (.Ok n) ∧
      n.val = s.m_kib.val / (4 * s.p.val) * (4 * s.p.val) ∧
      n.val % (4 * s.p.val) = 0 ∧ 8 * s.p.val ≤ n.val ∧ n.val ≤ s.m_kib.val := by
  obtain ⟨hp1, hp2, ht1, ht2, hm1, hm2⟩ := hv
  have hpos : 0 < 4 * s.p.val := by omega
  obtain ⟨e8, h8, v8⟩ := check s hp2
  obtain ⟨e4, h4, v4⟩ := mul 4#u32 s.p (by simp; omega)
  simp only [show (4#u32 : Std.U32).val = 4 from rfl] at v4
  obtain ⟨q, hq, vq⟩ := UScalar.div_spec s.m_kib (y := e4) (by rw [v4]; omega)
  have hqle : q.val * 4 * s.p.val ≤ s.m_kib.val := by
    rw [vq, v4, Nat.mul_assoc]; exact Nat.div_mul_le_self _ _
  have hqm : q.val ≤ s.m_kib.val := by rw [vq]; exact Nat.div_le_self _ _
  obtain ⟨q4, hq4, vq4⟩ := mul q 4#u32 (by simp; omega)
  obtain ⟨n, hn, vn⟩ := mul q4 s.p (by
    rw [vq4, show (4#u32 : Std.U32).val = 4 from rfl]; exact le_trans hqle (by omega))
  have hc : (UScalar.cast .Usize n).val = n.val := by
    rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt
    have := Usize.max_succ_eq_pow
    cases System.Platform.numBits_eq <;> simp_all [UScalarTy.numBits] <;> omega
  have hnv : n.val = s.m_kib.val / (4 * s.p.val) * (4 * s.p.val) := by
    rw [vn, vq4, vq, v4]; simp; ring
  have hge : 8 * s.p.val ≤ n.val := by
    rw [hnv]
    have : 2 ≤ s.m_kib.val / (4 * s.p.val) := (Nat.le_div_iff_mul_le hpos).2 (by omega)
    nlinarith
  refine ⟨UScalar.cast .Usize n, ?_, by rw [hc, hnv], by rw [hc, hnv]; exact Nat.mul_mod_left _ _,
    by rw [hc]; exact hge, by rw [hc, hnv]; exact Nat.div_mul_le_self _ _⟩
  unfold crypto.util.argon2.params.Params.blocks
  simp [core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains,
    core.cmp.impls.PartialOrdU32.le, crypto.util.argon2.params.MAX_P,
    crypto.util.argon2.params.MAX_T, max_m, h8, h4, hq, hq4, hn, lift,
    hp1, hp2, ht1, ht2, v8, hm1, hm2]

/-- **Parameters outside the bounds are refused.** -/
theorem blocks_refuses (s : crypto.util.argon2.params.Params)
    (hv : ¬ Valid s.p.val s.t.val s.m_kib.val) :
    crypto.util.argon2.params.Params.blocks s = ok (.Err .BadParams) := by
  unfold Valid at hv
  have hle : ∀ x y : Std.U32, core.cmp.impls.PartialOrdU32.le x y = decide (x.val ≤ y.val) :=
    fun _ _ => rfl
  have h16 : (16#u32 : Std.U32).val = 16 := rfl
  unfold crypto.util.argon2.params.Params.blocks
  by_cases hp : 1 ≤ s.p.val ∧ s.p.val ≤ 16
  · obtain ⟨hp1, hp2⟩ := hp
    obtain ⟨e8, h8, v8⟩ := check s hp2
    by_cases ht : 1 ≤ s.t.val ∧ s.t.val ≤ 16
    · obtain ⟨ht1, ht2⟩ := ht
      have hm : ¬ (8 * s.p.val ≤ s.m_kib.val ∧ s.m_kib.val ≤ 65536) := fun h =>
        hv ⟨hp1, hp2, ht1, ht2, h.1, h.2⟩
      simp [core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains, hle, h16,
        crypto.util.argon2.params.MAX_P, crypto.util.argon2.params.MAX_T, hp1, hp2, ht1, ht2,
        h8, v8, max_m]
      by_cases hm1 : 8 * s.p.val ≤ s.m_kib.val
      · have : ¬ s.m_kib.val ≤ 65536 := fun h => hm ⟨hm1, h⟩
        simp [hm1, this]
      · simp [hm1]
    · simp [core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains, hle, h16,
        crypto.util.argon2.params.MAX_P, crypto.util.argon2.params.MAX_T, hp1, hp2]
      by_cases h1 : 1 ≤ s.t.val
      · have : ¬ s.t.val ≤ 16 := fun h => ht ⟨h1, h⟩
        simp [h1, this]
      · simp [h1]
  · simp [core.ops.range.RangeInclusive.new, core.ops.range.RangeInclusive.contains, hle, h16,
      crypto.util.argon2.params.MAX_P]
    by_cases h1 : 1 ≤ s.p.val
    · have : ¬ s.p.val ≤ 16 := fun h => hp ⟨h1, h⟩
      simp [h1, this]
    · simp [h1]

#print axioms NonosExtraction.Argon2Blocks.blocks_rounds
#print axioms NonosExtraction.Argon2Blocks.blocks_refuses

end NonosExtraction.Argon2Blocks
