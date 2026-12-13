/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The big-endian reads of the TPM quote parser**, on the extracted
`be` and `tpm2b_end` of `src/security/tpm/quote/digest.rs`, with
`add_ok` and `sub_ok` for the `usize` sums of the parser. `be_spec`:
`be` never panics, and an `n`-byte read it answers lies inside the bytes
and is below `2^(8 n)`, for `n` at most 4. `tpm2b_end_spec`:
`tpm2b_end` never panics, and an end it answers is at least two past
the start and at most the length of the bytes.
-/

import NonosExtraction.QuoteDigestFoldRefinement

open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_quote_digest

set_option linter.hashCommand false

namespace NonosExtraction.QuoteDigest

theorem add_ok (x y : Std.Usize) (h : x.val + y.val ≤ Usize.max) :
    ∃ z, x + y = ok z ∧ z.val = x.val + y.val := by
  obtain ⟨z, hz, hv⟩ := WP.spec_imp_exists (Usize.add_spec (x := x) (y := y) h)
  exact ⟨z, hz, hv⟩

theorem sub_ok (x y : Std.Usize) (h : y.val ≤ x.val) :
    ∃ z, x - y = ok z ∧ z.val = x.val - y.val := by
  obtain ⟨z, hz, hv⟩ := WP.spec_imp_exists (Usize.sub_spec (x := x) (y := y) h)
  exact ⟨z, hz, hv.1⟩

theorem be_spec (b : Slice Std.U8) (at1 n : Std.Usize) (hn : n.val ≤ 4) :
    ∃ r, security.tpm.quote.digest.be b at1 n = ok r ∧
      ∀ v, r = .Ok v → at1.val + n.val ≤ b.length ∧ v.val < 2 ^ (8 * n.val) := by
  unfold security.tpm.quote.digest.be
  have hc := Usize.checked_add_bv_spec at1 n
  rcases hco : Usize.checked_add at1 n with _ | e <;> simp only [hco] at hc
  · refine ⟨_, by simp [lift, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual]; rfl, ?_⟩
    intro v h; cases h
  · simp [lift, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual,
      core.slice.Slice.get, core.slice.index.SliceIndexRangeUsizeSlice.get]
    by_cases hle : at1.val ≤ e.val ∧ e.val ≤ b.val.length
    · rw [if_pos hle]
      simp only [bind_tc_ok, core.slice.Slice.iter,
        core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.fold, List.drop_zero]
      have hlen : (List.slice at1.val e.val b.val).length = n.val := by
        simp [List.slice]; omega
      obtain ⟨r, hr, hrv⟩ := fold_be (List.slice at1.val e.val b.val) 0#u32 0 (by simp)
        (by rw [hlen]; omega)
      rw [hr]
      refine ⟨_, rfl, fun v hv => ?_⟩
      cases hv
      refine ⟨by simpa [hc.2.1] using hle.2, ?_⟩
      simpa [hlen] using hrv
    · rw [if_neg hle]
      exact ⟨_, rfl, by intro v h; cases h⟩

theorem tpm2b_end_spec (b : Slice Std.U8) (at1 : Std.Usize) :
    ∃ r, security.tpm.quote.digest.tpm2b_end b at1 = ok r ∧
      ∀ e, r = .Ok e → at1.val + 2 ≤ e.val ∧ e.val ≤ b.length := by
  unfold security.tpm.quote.digest.tpm2b_end
  obtain ⟨r, hr, hrv⟩ := be_spec b at1 2#usize (by decide)
  rw [hr]
  cases r with
  | Err e =>
    exact ⟨_, by simp [core.result.Result.Insts.CoreOpsTry.branch,
      core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual]; rfl,
      by intro v h; cases h⟩
  | Ok v =>
    have hv : v.val < 2 ^ 16 := (hrv v rfl).2
    have hcv : (UScalar.cast .Usize v).val = v.val :=
      UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by
        simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*] <;> omega)
    obtain ⟨i, hi, hiv⟩ := WP.spec_imp_exists
      (Usize.add_spec (x := 2#usize) (y := UScalar.cast .Usize v) (by rw [hcv]; scalar_tac))
    have hc := Usize.checked_add_bv_spec at1 i
    simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok, lift, hi]
    rcases hco : Usize.checked_add at1 i with _ | e <;> simp only [hco] at hc
    · exact ⟨_, by simp [core.option.Option.ok_or,
        core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual]; rfl,
        by intro v h; cases h⟩
    · simp only [core.option.Option.ok_or, bind_tc_ok]
      split
      · rename_i hle
        refine ⟨_, rfl, fun e' he => ?_⟩
        cases he
        refine ⟨by rw [hc.2.1, hiv]; simp, by simpa using hle⟩
      · exact ⟨_, rfl, by intro v h; cases h⟩

#print axioms tpm2b_end_spec
#print axioms be_spec

end NonosExtraction.QuoteDigest
