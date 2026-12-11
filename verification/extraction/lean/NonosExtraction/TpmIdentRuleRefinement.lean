/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What a TPM register window is, on the extracted code of
`src/security/tpm/transport/ident_rule.rs`.

The TPM transport probe asks `classify` which interface sits behind the
window before it talks to it. The theorem says it is CRB exactly when the
low nibble of TPM_INTERFACE_ID_0 is 1, and FIFO exactly when that nibble is 0
or 15 and TPM_ACCESS_0 is not all ones and has tpmRegValidSts (bit 7) set;
anything else is no TPM. So an empty window, which reads all ones or all
zeros, is never taken for a FIFO part. It never fails.
-/

import NonosExtraction.ModSecurityTpmTransportIdentRule.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_transport_ident_rule

set_option linter.hashCommand false

namespace NonosExtraction.TpmIdentRule

open security.tpm.transport.ident_rule

theorem classify_is_the_rule (id : Std.U32) (access : Std.U8) :
    security.tpm.transport.ident_rule.classify id access =
      ok (if id.val % 16 = 1 then some .Crb
          else if (id.val % 16 = 0 ∨ id.val % 16 = 15) ∧ access.val ≠ 255 ∧
              access.val.testBit 7 = true
            then some .Fifo else none) := by
  have hfifo : (if access != core.num.U8.MAX then
        (do let i ← lift (access &&& ACCESS_VALID); ok (i != 0#u8))
      else ok false : Result Bool) =
      ok (decide (access.val ≠ 255) && access.val.testBit 7) := by
    by_cases hm : access = core.num.U8.MAX
    · have hr : U8.rMax = 255 := rfl
      simp [hm, hr]
    · have : access.val ≠ 255 := fun e => hm (UScalar.eq_of_val_eq (by rw [e]; rfl))
      simp only [hm, bne_iff_ne, ne_eq, not_false_eq_true, ↓reduceIte, lift, bind_tc_ok]
      rw [Bits.reads_bit access ACCESS_VALID 0#u8 7 (by simp [ACCESS_VALID]) rfl]
      simp [this]
  unfold security.tpm.transport.ident_rule.classify
  rw [hfifo]
  simp only [lift, bind_tc_ok]
  have hn : (id &&& 15#u32).val = id.val % 16 := Bits.land_low_mask id 15#u32 4 rfl
  generalize id &&& 15#u32 = n at hn
  have hlt : id.val % 16 < 16 := Nat.mod_lt _ (by decide)
  rw [← hn] at hlt ⊢
  clear hn hfifo
  obtain ⟨bv⟩ := n
  have e : bv = BitVec.ofNat 32 bv.toNat := by simp
  have hv : bv.toNat < 16 := hlt
  simp only [show (⟨bv⟩ : Std.U32).val = bv.toNat from rfl]
  generalize hb : (decide (access.val ≠ 255) && access.val.testBit 7) = b
  have hb' : (access.val ≠ 255 ∧ access.val.testBit 7 = true) ↔ b = true := by
    rw [← hb]; simp
  rcases (by omega : bv.toNat = 0 ∨ bv.toNat = 1 ∨ bv.toNat = 2 ∨ bv.toNat = 3 ∨
      bv.toNat = 4 ∨ bv.toNat = 5 ∨ bv.toNat = 6 ∨ bv.toNat = 7 ∨ bv.toNat = 8 ∨
      bv.toNat = 9 ∨ bv.toNat = 10 ∨ bv.toNat = 11 ∨ bv.toNat = 12 ∨ bv.toNat = 13 ∨
      bv.toNat = 14 ∨ bv.toNat = 15)
    with h | h | h | h | h | h | h | h | h | h | h | h | h | h | h | h <;>
    rw [h] at e <;> subst e <;> cases b <;> simp_all

#print axioms NonosExtraction.TpmIdentRule.classify_is_the_rule

end NonosExtraction.TpmIdentRule
