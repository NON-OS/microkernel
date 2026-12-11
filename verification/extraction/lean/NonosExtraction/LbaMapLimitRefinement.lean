/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How much one NVMe request moves, on the extracted code of
`src/hardware/nvme_capsule/client/lba_map.rs`.

The controller reports MDTS, the largest transfer as a power of two in units
of 4 KiB pages, 0 meaning no limit. The bounce buffer of the client is the other
limit. The theorems:

- `max_transfer_bytes` never exceeds the buffer; with no MDTS limit (or one too
  wide for 64 bits) it is the buffer, and otherwise it is the smaller of the
  two;
- `lbas_per_request`, for a nonzero LBA size, never fails, and the LBAs it
  allows fit in the buffer.
-/

import NonosExtraction.ClientLbaMap

open Aeneas Aeneas.Std Result
open nonos_x_client_lba_map

set_option linter.hashCommand false

namespace NonosExtraction.LbaMapLimit

/-- **The transfer limit is the smaller of MDTS and the buffer.** -/
theorem max_transfer_is_the_limit (mdts : Std.U8) (buffer : Std.U64) :
    ∃ r, lba_map.max_transfer_bytes mdts buffer = ok r ∧
      r.val ≤ buffer.val ∧
      (mdts.val = 0 ∨ 64 ≤ mdts.val + 12 → r = buffer) ∧
      (mdts.val ≠ 0 → mdts.val + 12 < 64 →
        r.val = min (2 ^ (mdts.val + 12)) buffer.val) := by
  have hm : mdts.val < 256 := mdts.bv.isLt
  have hc : (UScalar.cast .U32 mdts).val = mdts.val := by
    rw [UScalar.cast_val_eq]
    apply Nat.mod_eq_of_lt
    simp only [UScalarTy.numBits]; omega
  obtain ⟨sh, hsh, hshv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := UScalar.cast .U32 mdts) (y := 12#u32)
      (by
        have e : UScalar.max .U32 = 4294967295 := by rw [UScalar.max_UScalarTy_U32_eq, U32.max_eq]
        rw [hc, e]; simp; omega))
  rw [hc] at hshv
  simp only [show (12#u32 : Std.U32).val = 12 from rfl] at hshv
  unfold lba_map.max_transfer_bytes
  simp only [lift, bind_tc_ok, hsh]
  by_cases h0 : mdts = 0#u8
  · have : mdts.val = 0 := by rw [h0]; rfl
    exact ⟨buffer, by simp [h0], le_refl _, fun _ => rfl, fun h => absurd this h⟩
  · have h0v : mdts.val ≠ 0 := fun e => h0 (UScalar.eq_of_val_eq (by rw [e]; rfl))
    have hbits : (core.num.U64.BITS : Std.U32).val = 64 := rfl
    by_cases hw : sh >= core.num.U64.BITS
    · have : 64 ≤ mdts.val + 12 := by
        have := (UScalar.le_equiv core.num.U64.BITS sh).1 hw
        omega
      exact ⟨buffer, by simp [h0, hw], le_refl _, fun _ => rfl, fun _ h => absurd h (by omega)⟩
    · have hlt : sh.val < 64 := by
        have := mt (UScalar.le_equiv core.num.U64.BITS sh).2 hw
        omega
      obtain ⟨l, hl, hlv, -⟩ := WP.spec_imp_exists
        (U64.ShiftLeft_spec 1#u64 sh (by simpa using hlt))
      have hlval : l.val = 2 ^ (mdts.val + 12) := by
        have e1 : (1#u64 : Std.U64).val = 1 := rfl
        have e2 : U64.size = 2 ^ 64 := by rw [Std.U64.size_def, Std.U64.numBits_def]; rfl
        rw [hlv, e1, Nat.one_shiftLeft, hshv, e2]
        exact Nat.mod_eq_of_lt (Nat.pow_lt_pow_right (by decide) (by omega))
      by_cases hb : l < buffer
      · have hbv : l.val < buffer.val := (UScalar.lt_equiv l buffer).1 hb
        refine ⟨l, by simp only [h0, hw, hl, hb, if_false, if_true, bind_tc_ok], by omega, fun h => by omega, fun _ _ => ?_⟩
        rw [hlval] at hbv ⊢; omega
      · have hbv : ¬ l.val < buffer.val := fun e => hb ((UScalar.lt_equiv l buffer).2 e)
        refine ⟨buffer, by simp only [h0, hw, hl, hb, if_false, bind_tc_ok], le_refl _, fun h => by omega, fun _ _ => ?_⟩
        rw [hlval] at hbv; omega

/-- **The LBAs one request moves fit in the buffer.** -/
theorem lbas_fit_the_buffer (mdts : Std.U8) (lba : Std.U32) (buffer : Std.U64)
    (hl : lba.val ≠ 0) :
    ∃ r, lba_map.lbas_per_request mdts lba buffer = ok r ∧
      r.val * lba.val ≤ buffer.val := by
  obtain ⟨m, hm, hmb, -, -⟩ := max_transfer_is_the_limit mdts buffer
  have hlb : lba.val < 2 ^ 32 := lba.bv.isLt
  have hc : (UScalar.cast .U64 lba).val = lba.val := by
    rw [UScalar.cast_val_eq]
    apply Nat.mod_eq_of_lt
    simp only [UScalarTy.numBits]; omega
  obtain ⟨q, hq, hqv⟩ := UScalar.div_spec m (y := UScalar.cast .U64 lba) (by rw [hc]; exact hl)
  refine ⟨q, ?_, ?_⟩
  · unfold lba_map.lbas_per_request
    simp only [hm, lift, bind_tc_ok, hq]
  · rw [hqv, hc]
    exact le_trans (Nat.div_mul_le_self _ _) hmb

#print axioms NonosExtraction.LbaMapLimit.max_transfer_is_the_limit
#print axioms NonosExtraction.LbaMapLimit.lbas_fit_the_buffer

end NonosExtraction.LbaMapLimit
