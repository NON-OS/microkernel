/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The checksum loop of the TPM2 table decoder**, on the extracted
`decode` loop of `src/security/tpm/transport/tpm2_table.rs`.
`decode_loop_spec`: the loop never panics and its sum is the sum of all
the bytes modulo 256.
-/

import NonosExtraction.ModSecurityTpmTransportTpm2Table.Funs

open Aeneas Aeneas.Std Result
open nonos_m_security_tpm_transport_tpm2_table

set_option linter.hashCommand false

namespace NonosExtraction.Tpm2Table

theorem decode_loop_spec (t : Slice Std.U8) :
    security.tpm.transport.tpm2_table.decode_loop t 0#u8 0#usize ⦃ s =>
      s.val = (t.val.map (·.val)).sum % 256 ⦄ := by
  unfold security.tpm.transport.tpm2_table.decode_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Std.U8 × Std.Usize) => t.length - st.2.val)
    (inv := fun (st : Std.U8 × Std.Usize) => st.2.val ≤ t.length ∧
      st.1.val = ((t.val.take st.2.val).map (·.val)).sum % 256)
  · rintro ⟨sum, i⟩ ⟨hi, hs⟩
    simp only at hi hs
    dsimp only
    unfold security.tpm.transport.tpm2_table.decode_loop.body
    step*
    · have hil : i.val < t.val.length := by scalar_tac
      have hs8 : UScalar.size UScalarTy.U8 = 256 := by simp only [UScalar.size]; scalar_tac
      refine ⟨by scalar_tac, ?_, by scalar_tac⟩
      rw [sum1_post, core.num.U8.wrapping_add_val_eq, hs8, hs, i3_post,
        List.take_succ_eq_append_getElem hil, i2_post]
      simp only [List.map_append, List.sum_append, List.map_cons, List.map_nil, List.sum_cons,
        List.sum_nil]
      omega
    · have : i.val = t.length := by scalar_tac
      rw [hs, this, List.take_of_length_le (by simp)]
  · simp

#print axioms decode_loop_spec

end NonosExtraction.Tpm2Table
