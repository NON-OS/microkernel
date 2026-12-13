/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The byte fold of the TPM quote reader `be`**, on the extracted
closure of `src/security/tpm/quote/digest.rs`. `fold_be`: folding up to
4 bytes into a `u32` as `v << 8 | x` never panics and stays below
`2^(8 k)` after `k` bytes.
-/

import NonosExtraction.ModSecurityTpmQuoteDigest.Funs
import NonosExtraction.Std.External

open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_quote_digest

set_option linter.hashCommand false

namespace NonosExtraction.QuoteDigest

theorem fold_be : ∀ (l : List Std.U8) (a : Std.U32) (m : Nat), a.val < 2 ^ (8 * m) →
    m + l.length ≤ 4 → ∃ r, NonosExtraction.Std.iterFold
      security.tpm.quote.digest.be.closure.Insts.CoreOpsFunctionFnMutPairU32SharedU8U32
      l a () = ok r ∧ r.val < 2 ^ (8 * (m + l.length))
  | [], a, m, ha, _ => ⟨a, rfl, by simpa using ha⟩
  | x :: xs, a, m, ha, hl => by
    obtain ⟨s, hs, hsv, -⟩ := WP.spec_imp_exists (U32.ShiftLeft_IScalar_spec a 8#i32 (by decide) (by decide))
    have hx : x.val < 2 ^ (8 * 1) := by have := x.hBounds; simp at this ⊢; omega
    have hm : m ≤ 3 := by simp at hl; omega
    have hsv' : s.val < 2 ^ (8 * (m + 1)) := by
      have h8 : (8#i32 : Std.I32).toNat = 8 := rfl
      have hz : U32.size = 2 ^ 32 := by first | decide | scalar_tac
      have hp : 2 ^ (8 * (m + 1)) = 2 ^ (8 * m) * 2 ^ 8 := by rw [← Nat.pow_add]; ring_nf
      have hq : 2 ^ (8 * (m + 1)) ≤ 2 ^ 32 := Nat.pow_le_pow_right (by norm_num) (by omega)
      rw [hsv, h8, Nat.shiftLeft_eq, hz, Nat.mod_eq_of_lt (by omega)]
      rw [hp]; exact Nat.mul_lt_mul_of_pos_right ha (by norm_num)
    let o : Std.U32 := s ||| core.convert.num.FromU32U8.from x
    have hov : o.val < 2 ^ (8 * (m + 1)) := by
      simp only [o, UScalar.val_or]
      apply Nat.or_lt_two_pow hsv'
      rw [core.convert.num.FromU32U8.from_val_eq]
      exact lt_of_lt_of_le hx (Nat.pow_le_pow_right (by norm_num) (by omega))
    obtain ⟨r, hr, hrv⟩ := fold_be xs o (m + 1) hov (by simp at hl; omega)
    refine ⟨r, ?_, by simpa [Nat.add_assoc, Nat.add_comm 1] using hrv⟩
    have e : security.tpm.quote.digest.be.closure.Insts.CoreOpsFunctionFnMutPairU32SharedU8U32.call_mut
        () (a, x) = ok (o, ()) := by
      unfold security.tpm.quote.digest.be.closure.Insts.CoreOpsFunctionFnMutPairU32SharedU8U32.call_mut
      simp [hs, lift, o]
    simp only [NonosExtraction.Std.iterFold, e, bind_tc_ok]
    exact hr

#print axioms fold_be

end NonosExtraction.QuoteDigest
