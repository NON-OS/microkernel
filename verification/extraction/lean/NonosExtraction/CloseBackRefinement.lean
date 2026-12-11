/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The Delete loop of `close` only takes capabilities away.** `CellsBack t0 t`:
every capability in `t` sits in the same slot of `t0` and names the same
object. `close_loop_back`: from `Good` tables whose table `pid` is live
and acting, with the clock room `close_loop_spec` takes, every state the
Delete loop of `life::close` (src/capabilities/core/life.rs) returns keeps
`CellsBack` of the start. Each turn deletes one slot of its own table
through `step_delete`, which points the children of the slot at its
parent (`repoint`) and keeps every object. Partial correctness
(`loop_partial`): the loop returned.
-/
import NonosExtraction.CapCoreCloseLoopRefinement
import NonosExtraction.CapCoreUnlinkShapeRefinement
import NonosExtraction.CapCoreLifeRunRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

def CellsBack (t0 t : Tables) : Prop :=
  ∀ y k, cell t y = some k → ∃ k0, cell t0 y = some k0 ∧ k.object = k0.object

theorem acts_abs (kd : Std.U8 → Formal.Cap.Kind) (b : Formal.Cap.St) (t t' : Tables)
    (c c' : Std.U64) (p : Nat) (ha : Formal.Cap.Acts (abs kd b t c) p) (hl : liveN t' p = true) :
    Formal.Cap.Acts (abs kd b t' c') p := by
  obtain ⟨_, u, hu, hs⟩ := ha
  exact ⟨by rw [maskOf_abs kd b t' c' p hl]; simp, u, hu, hs⟩

theorem close_loop_back (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (b : Formal.Cap.St)
    (t0 : Tables) (pid : Std.U32) (i : Std.Usize) (hi : i.val = pid.val)
    (h64 : System.Platform.numBits = 64) (h1 : Held) (slot : Std.Usize)
    (R : (alloc.vec.Vec capabilities.core.types.Table) × (alloc.vec.Vec Std.Usize) ×
      (alloc.vec.Vec (alloc.vec.Vec Std.U32)) × capabilities.core.objects.Objects ×
      capabilities.core.quota.Quota × capabilities.core.waits.Waits × Ipc ×
      capabilities.core.ipc.notify.Notes × Std.U64)
    (G : Good P kd h1.tables) (hl : liveB h1.tables pid = true)
    (ha : Formal.Cap.Acts (abs kd b h1.tables h1.clock) pid.val) (hs1 : 1 ≤ slot.val)
    (hs : slot.val ≤ 4096)
    (hclk : h1.clock.val + (4096 - slot.val) ≤ U64.max) (hb : CellsBack t0 h1.tables)
    (e : capabilities.core.life.close_loop h1 pid i slot = ok R) : CellsBack t0 R.1 := by
  unfold capabilities.core.life.close_loop at e
  refine loop_partial _ (fun (x : Held × Std.Usize) => Good P kd x.1.tables ∧
      liveB x.1.tables pid = true ∧ Formal.Cap.Acts (abs kd b x.1.tables x.1.clock) pid.val ∧
      1 ≤ x.2.val ∧ x.2.val ≤ 4096 ∧ x.1.clock.val + (4096 - x.2.val) ≤ U64.max ∧ CellsBack t0 x.1.tables)
    (fun R => CellsBack t0 R.1) ?_ (h1, slot) R ⟨G, hl, ha, hs1, hs, hclk, hb⟩ e
  rintro ⟨h2, sl⟩ ⟨G2, hl2, ha2, hs1', hs2, hc2, hb2⟩ r er
  simp only at er G2 hl2 ha2 hs1' hs2 hc2 hb2
  unfold capabilities.core.life.close_loop.body at er
  obtain ⟨t, et, er⟩ := bind_ok_inv er
  simp only at er
  split at er
  · rename_i hlt
    have hil : i.val < h2.tables.val.length := by have := lt_of_liveB hl2; rw [hi]; exact this
    have tv : t = h2.tables.val[i.val] := by
      simp only [alloc.vec.Vec.index_slice_index] at et
      unfold alloc.vec.Vec.index_usize at et
      simp only [alloc.vec.Vec.getElem?_Nat_eq, List.getElem?_eq_getElem hil] at et
      injection et with et; exact et.symm
    have hrow : t.slots.val.length ≤ 4096 := G2.rows t (by rw [tv]; exact List.getElem_mem hil)
    have hsl : sl.val < 4096 := by scalar_tac
    have hsln : sl.val < t.slots.val.length := by scalar_tac
    obtain ⟨o, eo, er⟩ := bind_ok_inv er
    have ov : o = t.slots.val[sl.val] := by
      simp only [alloc.vec.Vec.index_slice_index] at eo
      unfold alloc.vec.Vec.index_usize at eo
      simp only [alloc.vec.Vec.getElem?_Nat_eq, List.getElem?_eq_getElem hsln] at eo
      injection eo with eo; exact eo.symm
    have hcast : (UScalar.cast .U32 sl).val = sl.val := by
      rw [UScalar.cast_val_eq]; exact Nat.mod_eq_of_lt (by simp [UScalarTy.numBits]; omega)
    have hcell : cell h2.tables ⟨pid, UScalar.cast .U32 sl⟩ = o := by
      have hT : h2.tables.val[pid.val]? = some t := by
        rw [← hi, List.getElem?_eq_getElem hil, tv]
      have hlv : t.live = true := by
        have := hl2; unfold liveB at this; rw [hT] at this; exact this
      unfold cell; rw [hT]; simp only
      rw [if_pos ⟨hlv, by rw [hcast]; omega⟩, hcast, List.getElem?_eq_getElem hsln, ov]
      rfl
    obtain ⟨⟨v, i2⟩, ev, er⟩ := bind_ok_inv er
    obtain ⟨sl1, esl, er⟩ := bind_ok_inv er
    have hsl1 : sl1.val = sl.val + 1 := by
      have := UScalar.add_equiv sl 1#usize; rw [esl] at this; simp at this; omega
    injection er with er; subst er
    simp only
    cases o with
    | none =>
      simp only [Result.ok.injEq, Prod.mk.injEq] at ev; obtain ⟨rfl, rfl⟩ := ev
      exact ⟨G2, hl2, ha2, by omega, by omega, by omega, hb2⟩
    | some k =>
      simp only [lift, bind_tc_ok, alloc.vec.Vec.deref_mut] at ev
      obtain ⟨⟨r1, s1, i4⟩, est, ev⟩ := bind_ok_inv ev
      obtain ⟨⟨hok, hc4, hcl, -, hokb⟩, -, G4⟩ := spec_of (step_delete P kd b
        ⟨h2.tables.val, h2.tables.property⟩ h2.clock pid (UScalar.cast .U32 sl) k G2 h64 hl2 hcell
        (by omega) ha2) est
      simp only at hok hc4 hcl hokb G4
      subst hok
      simp [core.result.Result.is_err] at ev
      obtain ⟨rfl, rfl⟩ := ev
      have hl4 : liveB s1 pid = true := by
        have ho := okB_of_cell (t := h2.tables) (x := ⟨pid, UScalar.cast .U32 sl⟩) (by rw [hcell]; simp)
        exact liveB_of_okB (by rw [hokb]; exact ho)
      refine ⟨G4, hl4, acts_abs kd b _ _ _ _ _ ha2 (liveN_of_liveB hl4), by omega, by omega,
        by omega, ?_⟩
      intro y k' hy
      change cell s1 y = some k' at hy
      rw [hcl] at hy
      split at hy
      · cases hy
      · obtain ⟨k1, hk1, rfl⟩ := Option.map_eq_some_iff.mp hy
        obtain ⟨k0, hk0, ho⟩ := hb2 y k1 hk1
        refine ⟨k0, hk0, ?_⟩
        unfold repoint; split <;> exact ho
  · cases er; exact hb2

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.close_loop_back
