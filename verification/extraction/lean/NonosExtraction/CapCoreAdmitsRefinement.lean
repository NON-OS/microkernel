/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The derive checks of `src/capabilities/core`, on the extracted code: when
`slot::admits` answers yes, the class mask of the table has the bit of the class in the
specification sense (`admits_has`); and a request whose rights have no bit
outside the source is `Within` them (`within_of_and_not`).
-/

import NonosExtraction.CapCoreAbsPutRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem admits_has (t : Tables) (pid : Std.U32) (cls : Std.U8) :
    capabilities.core.slot.admits t pid cls ⦃ b => b = true →
      liveN t pid.val = true ∧ Formal.has (maskN t pid.val) cls.val = true ⦄ := by
  unfold capabilities.core.slot.admits
  rw [live_spec]; simp only [bind_tc_ok]
  split
  · rename_i hl
    split
    · rename_i hc
      simp only [lift, bind_tc_ok]
      have hlt : pid.val < t.length := by
        unfold liveB at hl; cases e : t.val[pid.val]? with
        | none => rw [e] at hl; cases hl
        | some T => exact (List.getElem?_eq_some_iff.mp e).1
      rw [idx_eq t _ (by rw [cast_u32_usize]; exact hlt)]
      simp only [bind_tc_ok]
      step*
      intro hb
      have he : i1 &&& 1#u64 = 1#u64 := by simpa using hb
      have hv : i1.val &&& 1 = 1 := by
        have := congrArg (fun x : Std.U64 => x.val) he
        simpa using this
      obtain ⟨T, eT⟩ : ∃ T, t.val[pid.val]? = some T := ⟨_, List.getElem?_eq_getElem hlt⟩
      have hT : t.val[pid.val] = T := (List.getElem?_eq_some_iff.mp eT).2
      have hm : i1.val = T.mask.val >>> cls.val := by
        rw [i1_post1, ← hT]; simp only [cast_u32_usize]
      refine ⟨?_, ?_⟩
      · have hb32 : pid.val < 2 ^ 32 := by scalar_tac
        unfold liveN; rw [if_pos hb32, eT]
        unfold liveB at hl; rw [eT] at hl; exact hl
      · unfold Formal.has maskN; rw [eT]
        simp only [Nat.testBit, ← hm]
        rw [Nat.land_comm, hv]; rfl
    · simp
  · simp

theorem within_of_and_not (r kr : Std.U16) (h : (r &&& ~~~kr).val = 0) : Formal.Within r.val kr.val := by
  unfold Formal.Within Formal.excess
  apply Nat.eq_of_testBit_eq; intro i
  have hb := congrArg (fun x => x.testBit i) h
  simp only [Nat.zero_testBit] at hb ⊢
  rw [Nat.testBit_xor, Nat.testBit_and]
  have e1 : ∀ x : Std.U16, x.val.testBit i = x.bv.getLsbD i := fun x => by
    rw [← BitVec.testBit_toNat]; rfl
  rw [e1 r, e1 kr]
  rw [e1] at hb
  simp only [UScalar.bv_and, UScalar.bv_not, BitVec.getLsbD_and, BitVec.getLsbD_not] at hb
  by_cases hi : i < 16
  · have : i < UScalarTy.U16.numBits := by simpa using hi
    simp at hb
    cases hr : r.bv.getLsbD i <;> cases hk : kr.bv.getLsbD i <;> simp_all
  · have : r.bv.getLsbD i = false := BitVec.getLsbD_of_ge _ _ (by show 16 ≤ i; omega)
    simp [this]

end NonosExtraction.CapCoreView
