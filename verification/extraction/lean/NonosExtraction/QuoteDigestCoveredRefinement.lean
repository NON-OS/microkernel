/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The PCR digest a TPM quote covers is the last 32 bytes of the attest
structure**, on the extracted `covered` of
`src/security/tpm/quote/digest.rs`. `covered_spec`: for attest bytes at
least 300 short of the top of `usize`, `covered` never panics, and when
it answers `Ok`, the digest it returns is exactly the last 32 bytes of
the attest structure and the PCR selection is under 256 bytes. The reads
it is built from are in `QuoteDigestBytesRefinement.lean`.
-/

import NonosExtraction.QuoteDigestBytesRefinement

open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_quote_digest

set_option linter.hashCommand false

namespace NonosExtraction.QuoteDigest

/-- An error answered by a read closes the goal: `covered` answers it too. -/
local macro "close_err" : tactic => `(tactic| (
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok,
    core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual]
  exact ⟨_, rfl, fun _ h => by cases h⟩))

theorem covered_spec (attest : Slice Std.U8) (hlen : attest.length + 300 ≤ Usize.max) :
    ∃ r, security.tpm.quote.digest.covered attest = ok r ∧ ∀ c, r = .Ok c →
      c.digest.val = attest.val.drop (attest.length - 32) ∧ c.digest.length = 32 ∧
      c.select.length < 256 := by
  unfold security.tpm.quote.digest.covered
  obtain ⟨r, hr, hrv⟩ := tpm2b_end_spec attest 6#usize; rw [hr]
  cases r with
  | Err e => close_err
  | Ok val =>
  obtain ⟨h0, h0'⟩ := hrv val rfl
  simp only [core.result.Result.Insts.CoreOpsTry.branch, bind_tc_ok]
  obtain ⟨r, hr, hrv⟩ := tpm2b_end_spec attest val; rw [hr]
  cases r with
  | Err e => close_err
  | Ok val1 =>
  obtain ⟨h1, h1'⟩ := hrv val1 rfl
  simp only [bind_tc_ok]
  obtain ⟨i, hi, hiv⟩ := add_ok 17#usize 8#usize (by scalar_tac)
  have hc := Usize.checked_add_bv_spec val1 i
  rcases hco : Usize.checked_add val1 i with _ | val2 <;> simp only [hco] at hc
  · simp at hiv; omega
  simp only [hi, hco, lift, core.option.Option.ok_or, bind_tc_ok]
  obtain ⟨r, hr, hrv⟩ := be_spec attest val2 4#usize (by decide); rw [hr]
  cases r with
  | Err e => close_err
  | Ok val3 =>
  have h3 := (hrv val3 rfl).1
  simp only [bind_tc_ok]
  split
  · exact ⟨_, rfl, fun _ h => by cases h⟩
  obtain ⟨i1, hi1, hi1v⟩ := add_ok val2 4#usize (by scalar_tac)
  rw [hi1]; simp only [bind_tc_ok]
  obtain ⟨r, hr, hrv⟩ := be_spec attest i1 2#usize (by decide); rw [hr]
  cases r with
  | Err e => close_err
  | Ok val4 =>
  simp only [bind_tc_ok]
  obtain ⟨i2, hi2, hi2v⟩ := add_ok val2 6#usize (by scalar_tac)
  rw [hi2]; simp only [bind_tc_ok]
  obtain ⟨r, hr, hrv⟩ := be_spec attest i2 1#usize (by decide); rw [hr]
  cases r with
  | Err e => close_err
  | Ok val5 =>
  have h5 : val5.val < 256 := by simpa using (hrv val5 rfl).2
  simp only [bind_tc_ok]
  have hsz : (UScalar.cast .Usize val5).val = val5.val :=
    UScalar.cast_val_mod_pow_of_inBounds_eq _ _ (by
      simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*] <;> omega)
  obtain ⟨i3, hi3, hi3v⟩ := add_ok val2 7#usize (by scalar_tac)
  rw [hi3]; simp only [bind_tc_ok]
  obtain ⟨i4, hi4, hi4v⟩ := add_ok i3 (UScalar.cast .Usize val5) (by rw [hsz]; scalar_tac)
  rw [hi4]
  simp only [bind_tc_ok, core.slice.Slice.get, core.slice.index.SliceIndexRangeUsizeSlice.get]
  split
  · rename_i hin
    simp only [bind_tc_ok]
    obtain ⟨r, hr, hrv⟩ := tpm2b_end_spec attest i4; rw [hr]
    cases r with
    | Err e => close_err
    | Ok val7 =>
    obtain ⟨h7, h7'⟩ := hrv val7 rfl
    simp only [bind_tc_ok]
    split
    · exact ⟨_, rfl, fun _ h => by cases h⟩
    rename_i hne
    have hv7 : val7.val = attest.length := by simpa using hne
    obtain ⟨i6, hi6, hi6v⟩ := sub_ok val7 i4 (by omega)
    rw [hi6]; simp only [bind_tc_ok]
    obtain ⟨i7, hi7, hi7v⟩ := sub_ok i6 2#usize (by simp; omega)
    rw [hi7]; simp only [bind_tc_ok]
    split
    · exact ⟨_, rfl, fun _ h => by cases h⟩
    rename_i h32
    have h32' : i7.val = 32 := by simpa using h32
    obtain ⟨i8, hi8, hi8v⟩ := add_ok i4 2#usize (by scalar_tac)
    rw [hi8]
    simp only [bind_tc_ok, core.slice.index.Slice.index, core.slice.index.SliceIndexRangeUsizeSlice.index]
    rw [if_pos (by scalar_tac)]
    refine ⟨_, rfl, fun c hc => ?_⟩
    cases hc
    have hi8' : i8.val = attest.length - 32 := by scalar_tac
    have hl32 : 32 ≤ attest.length := by scalar_tac
    refine ⟨?_, ?_, ?_⟩
    · simp only [List.slice, hi8', hv7]; exact List.take_of_length_le (by simp only [List.length_drop]; scalar_tac)
    · simp only [Slice.length, List.slice, List.length_take, List.length_drop]; scalar_tac
    · simp only [Slice.length, List.slice, List.length_take, List.length_drop]; scalar_tac
  · simp only [bind_tc_ok]
    close_err

#print axioms covered_spec

end NonosExtraction.QuoteDigest
