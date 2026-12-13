/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The Delete loop of `core::mask::narrow`.** `narrow_loop_spec`: from slot 1,
each capability the new mask shuts out goes through a `Step.delete`, the
tables stay `Good`, what is left is admitted, and the state is `MReached`.
With a tick per slot of clock room no Delete is refused.
-/

import NonosExtraction.CapCoreMaskDeleteRefinement
import NonosExtraction.CapCoreMaskShapeRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

namespace NonosExtraction.CapCoreMask

theorem narrow_loop_spec (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (s0 : St)
    (pid : Std.U32) (i : Std.Usize) (hi : i.val = pid.val) (m : Std.U64)
    (h64 : System.Platform.numBits = 64) (n : Nat) :
    ∀ (t : Tables) (clock : Std.U64) (gone slot : Std.Usize),
      Good P kd t → t.val.length = n → liveB t pid = true → 1 ≤ slot.val → slot.val ≤ 4096 → gone.val ≤ slot.val →
      (∀ hd : Std.U32, hd.val < slot.val → ∀ k, cell t ⟨pid, hd⟩ = some k →
        Formal.has m.val k.class.val = true) →
      clock.val + (4096 - slot.val) ≤ U64.max →
      MReached P kd s0 t clock pid.val m.val gone.val →
    capabilities.core.mask.narrow_loop t clock pid m i gone slot ⦃ R =>
      Good P kd R.2.1 ∧ R.2.1.val.length = n ∧ liveB R.2.1 pid = true ∧
      (∀ hd k, cell R.2.1 ⟨pid, hd⟩ = some k → Formal.has m.val k.class.val = true) ∧
      MReached P kd s0 R.2.1 R.2.2 pid.val m.val R.1.val ⦄ := by
  intro t clock gone slot G hn hl hs1 hs2 hg had hclk hr
  unfold capabilities.core.mask.narrow_loop
  apply loop.spec_decr_nat
    (measure := fun (st : Tables × Std.U64 × Std.Usize × Std.Usize) => 4097 - st.2.2.2.val)
    (inv := NarrowInv P kd s0 pid m n)
  · rintro ⟨t2, c2, g2, sl⟩ ⟨G2, hn2, hl2, hs3, hs4, hg2, had2, hclk2, hr2⟩
    unfold capabilities.core.mask.narrow_loop.body NarrowInv
    simp only at G2 hn2 hl2 hs3 hs4 hg2 had2 hclk2 hr2
    step*
    · have := lt_of_liveB hl2; rw [hi]; exact this
    · rename_i hlt
      have hil : i.val < t2.val.length := by have := lt_of_liveB hl2; rw [hi]; exact this
      have hrow : t.slots.val.length ≤ 4096 := G2.rows t (by rw [t_post]; exact List.getElem_mem hil)
      obtain ⟨hsl, hsln⟩ : sl.val < 4096 ∧ sl.val < t.slots.val.length := ⟨by scalar_tac, by scalar_tac⟩
      have hcast : (UScalar.cast .U32 sl).val = sl.val := by
        rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (by simp [UScalarTy.numBits]; omega)
      have hcell : cell t2 ⟨pid, UScalar.cast .U32 sl⟩ = o := by
        have hT : t2.val[pid.val]? = some t := by
          rw [← hi, List.getElem?_eq_getElem hil, t_post]
        have hlv : t.live = true := by
          have := hl2; unfold liveB at this; rw [hT] at this; exact this
        unfold cell; rw [hT]; simp only
        rw [if_pos ⟨hlv, by rw [hcast]; omega⟩, hcast, List.getElem?_eq_getElem hsln, o_post]
        rfl
      have hsame : ∀ hd : Std.U32, hd.val = sl.val → hd = UScalar.cast .U32 sl := by
        intro hd e; exact UScalar.eq_of_val_eq (by rw [hcast, e])
      cases o with
      | none =>
        simp only [bind_tc_ok]
        step*
        refine ⟨G2, hn2, hl2, by scalar_tac, by scalar_tac, by scalar_tac, ?_, by scalar_tac, hr2, by scalar_tac⟩
        intro hd hlt' k hk
        by_cases he : hd.val = sl.val
        · rw [hsame hd he, hcell] at hk; cases hk
        · exact had2 hd (by scalar_tac) k hk
      | some k =>
        step with shut_out_spec
        split
        · rename_i hb
          obtain ⟨s, hsteps, habs, hacts, hsb, h0, hi0⟩ := hr2
          simp only [lift, bind_tc_ok]
          obtain ⟨⟨r, u, c3⟩, hres, hpost⟩ := WP.spec_imp_exists
            (mask_delete P kd s t2 c2 pid (UScalar.cast .U32 sl) k m.val G2 h64 hl2 hcell (by scalar_tac) habs hacts)
          obtain ⟨hr0, Gu, hrows, hc3, hcells, hok, hstep, habs'⟩ := hpost
          simp only at hr0 Gu hrows hc3 hcells hok hstep habs'
          subst hr0
          simp [hres, core.result.Result.is_err]
          step*
          have hlu : liveB u pid = true := by
            have ho := okB_of_cell (t := t2) (x := ⟨pid, UScalar.cast .U32 sl⟩) (by rw [hcell]; simp)
            have ho' : okB u pid (UScalar.cast .U32 sl) = true := by rw [hok]; exact ho
            exact liveB_of_okB ho'
          refine ⟨Gu, by rw [rows_length hrows, hn2], hlu, by scalar_tac, by scalar_tac, by scalar_tac, ?_, by scalar_tac,
            ⟨_, DelChain.tail _ hsteps hstep, habs', acts_deletePost _ _ _ _ hacts, sameBut_deletePost _ _ hsb,
              fun e => by scalar_tac, fun _ => ipc_reached _ _ g2.val h0 hi0⟩, by scalar_tac⟩
          intro hd hlt' k' hk'
          rw [hcells] at hk'
          split at hk'
          · cases hk'
          · rename_i hne
            have hlt2 : hd.val < sl.val := by
              by_contra hc
              apply hne; congr 1; exact UScalar.eq_of_val_eq (by rw [hcast]; scalar_tac)
            cases e : cell t2 ⟨pid, hd⟩ with
            | none => rw [e] at hk'; cases hk'
            | some k0 =>
              rw [e] at hk'
              have hk0 : repoint ⟨pid, UScalar.cast .U32 sl⟩ k.parent k0 = k' := by
                simpa using hk'
              subst hk0
              unfold repoint; split
              · exact had2 hd hlt2 k0 e
              · exact had2 hd hlt2 k0 e
        · rename_i hb
          step*
          refine ⟨G2, hn2, hl2, by scalar_tac, by scalar_tac, by scalar_tac, ?_, by scalar_tac, hr2, by scalar_tac⟩
          intro hd hlt' k' hk'
          by_cases he : hd.val = sl.val
          · rw [hsame hd he, hcell] at hk'; cases hk'
            have hf : tables1 = false := by simpa using hb
            rw [hf] at clock1; simpa using clock1.symm
          · exact had2 hd (by scalar_tac) k' hk'
    · rename_i hge
      have hil : i.val < t2.val.length := by have := lt_of_liveB hl2; rw [hi]; exact this
      have hT : t2.val[pid.val]? = some t := by
        rw [← hi, List.getElem?_eq_getElem hil, t_post]
      exact ⟨G2, hn2, hl2, admit_rest hT (by scalar_tac) had2, hr2⟩
  · exact ⟨G, hn, hl, hs1, hs2, hg, had, hclk, hr⟩

end NonosExtraction.CapCoreMask
