/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The narrow loop keeps whatever one Delete of its own keeps.**
`narrow_loop_pred`: for any property of tables that one Delete of a slot
of table `pid` keeps (`DelStep`), from `Good` tables whose table `pid` is
live and acting, with the clock room `narrow_loop_spec` takes, every state
the loop of `mask::narrow` (src/capabilities/core/mask.rs), as Aeneas
extracted it, returns has it. Partial correctness (`loop_partial`): the
loop returned.
-/
import NonosExtraction.NarrowBackRefinement
import NonosExtraction.CloseLoopPredRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

theorem narrow_loop_pred (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (b : Formal.Cap.St)
    (pid : Std.U32) (Q : Tables → Prop) (hQ : ∀ t t', Q t → DelStep pid t t' → Q t') (m : Std.U64) (i : Std.Usize) (hi : i.val = pid.val)
    (h64 : System.Platform.numBits = 64) (t : Tables) (c : Std.U64) (gone slot : Std.Usize)
    (R : Std.Usize × Tables × Std.U64)
    (G : Good P kd t) (hl : liveB t pid = true) (ha : Formal.Cap.Acts (abs kd b t c) pid.val)
    (hs1 : 1 ≤ slot.val) (hs : slot.val ≤ 4096) (hclk : c.val + (4096 - slot.val) ≤ U64.max)
    (hb : Q t)
    (e : capabilities.core.mask.narrow_loop t c pid m i gone slot = ok R) : Q R.2.1 := by
  unfold capabilities.core.mask.narrow_loop at e
  refine loop_partial _ (fun (x : Tables × Std.U64 × Std.Usize × Std.Usize) => Good P kd x.1 ∧
      liveB x.1 pid = true ∧ Formal.Cap.Acts (abs kd b x.1 x.2.1) pid.val ∧ 1 ≤ x.2.2.2.val ∧
      x.2.2.2.val ≤ 4096 ∧ x.2.1.val + (4096 - x.2.2.2.val) ≤ U64.max ∧ Q x.1)
    (fun R => Q R.2.1) ?_ (t, c, gone, slot) R ⟨G, hl, ha, hs1, hs, hclk, hb⟩ e
  rintro ⟨t2, c2, g2, sl⟩ ⟨G2, hl2, ha2, hs1', hs2, hc2, hb2⟩ r er
  simp only at er G2 hl2 ha2 hs1' hs2 hc2 hb2
  unfold capabilities.core.mask.narrow_loop.body at er
  obtain ⟨T, eT, er⟩ := bind_ok_inv er
  simp only at er
  split at er
  · rename_i hlt
    have hil : i.val < t2.val.length := by have := lt_of_liveB hl2; rw [hi]; exact this
    rw [idx_eq t2 i hil] at eT; injection eT with eT; subst eT
    have hrow : t2.val[i.val].slots.val.length ≤ 4096 := G2.rows _ (List.getElem_mem hil)
    have hsl : sl.val < 4096 := by scalar_tac
    have hsln : sl.val < t2.val[i.val].slots.val.length := by scalar_tac
    obtain ⟨o, eo, er⟩ := bind_ok_inv er
    have ov : o = t2.val[i.val].slots.val[sl.val] := by
      simp only [alloc.vec.Vec.index_slice_index] at eo
      unfold alloc.vec.Vec.index_usize at eo
      simp only [alloc.vec.Vec.getElem?_Nat_eq, List.getElem?_eq_getElem hsln] at eo
      injection eo with eo; exact eo.symm
    have hcast : (UScalar.cast .U32 sl).val = sl.val := by
      rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (by simp [UScalarTy.numBits]; omega)
    have hcell : cell t2 ⟨pid, UScalar.cast .U32 sl⟩ = o := by
      have hT : t2.val[pid.val]? = some t2.val[i.val] := by
        rw [← hi, List.getElem?_eq_getElem hil]
      have hlv : (t2.val[i.val]).live = true := by
        have := hl2; unfold liveB at this; rw [hT] at this; exact this
      unfold cell; rw [hT]; simp only
      rw [if_pos ⟨hlv, by rw [hcast]; omega⟩, hcast, List.getElem?_eq_getElem hsln, ov]
      rfl
    obtain ⟨⟨t3, c3, g3⟩, ev, er⟩ := bind_ok_inv er
    obtain ⟨sl1, esl, er⟩ := bind_ok_inv er
    have hsl1 : sl1.val = sl.val + 1 := by
      have := UScalar.add_equiv sl 1#usize; rw [esl] at this; simp at this; omega
    injection er with er; subst er
    simp only
    have same : t3 = t2 ∧ c3 = c2 ∨ (Good P kd t3 ∧ liveB t3 pid = true ∧ c3.val = c2.val + 1 ∧
        DelStep pid t2 t3) := by
      cases o with
      | none =>
        simp only [Result.ok.injEq, Prod.mk.injEq] at ev; exact Or.inl ⟨ev.1.symm, ev.2.1.symm⟩
      | some k =>
        obtain ⟨bs, -, ev⟩ := bind_ok_inv ev
        split at ev
        · simp only [lift, bind_tc_ok] at ev
          obtain ⟨⟨r1, s1, i4⟩, est, ev⟩ := bind_ok_inv ev
          obtain ⟨⟨hok, hc4, hcl, -, hokb⟩, -, G4⟩ := spec_of (step_delete P kd b t2 c2 pid
            (UScalar.cast .U32 sl) k G2 h64 hl2 hcell (by omega) ha2) est
          simp only at hok hc4 hcl hokb G4
          subst hok
          simp [core.result.Result.is_err] at ev
          obtain ⟨_, -, ev⟩ := bind_ok_inv ev
          simp only [Result.ok.injEq, Prod.mk.injEq] at ev
          obtain ⟨rfl, rfl, -⟩ := ev
          have ho := okB_of_cell (t := t2) (x := ⟨pid, UScalar.cast .U32 sl⟩) (by rw [hcell]; simp)
          exact Or.inr ⟨G4, liveB_of_okB (by rw [hokb]; exact ho), hc4, _, k.parent, rfl, hcl⟩
        · simp only [Result.ok.injEq, Prod.mk.injEq] at ev; exact Or.inl ⟨ev.1.symm, ev.2.1.symm⟩
    rcases same with ⟨rfl, rfl⟩ | ⟨G3, hl3, hc3, hb3⟩
    · exact ⟨G2, hl2, ha2, by omega, by omega, by omega, hb2⟩
    · exact ⟨G3, hl3, acts_abs kd b _ _ _ _ _ ha2 (liveN_of_liveB hl3), by omega, by omega,
        by omega, hQ _ _ hb2 hb3⟩
  · cases er; exact hb2

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.narrow_loop_pred
