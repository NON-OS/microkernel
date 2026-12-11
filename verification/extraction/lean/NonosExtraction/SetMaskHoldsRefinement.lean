/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A class mask change leaves no holding there was not.** `narrow_back`:
`mask::narrow` (src/capabilities/core/mask.rs), as Aeneas extracted it,
keeps `CellsBack` of its start, its mask write keeping every cell
(`shape_setMask`) and its loop only deleting (`narrow_loop_back`).
`set_mask_holds_back`: after `mask::set_mask` every holding is one there
was before. `set_mask_confined`: holdings stay inside any policy the start
obeyed, with no transfer closure needed. The premises are those
`set_mask_refines` takes for `narrow`.
-/
import NonosExtraction.NarrowBackRefinement
import NonosExtraction.CloseHoldsRefinement
import NonosExtraction.CapCoreSetMaskRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView
open NonosExtraction.CapCoreMask

theorem narrow_back (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (b : Formal.Cap.St)
    (tb : Tables) (c : Std.U64) (pid : Std.U32) (m : Std.U64) (G : Good P kd tb)
    (h64 : System.Platform.numBits = 64) (hl : liveB tb pid = true)
    (hclk : c.val + 4096 ≤ U64.max) (ha : Formal.Cap.Acts (abs kd b tb c) pid.val)
    (R : Std.Usize × Tables × Std.U64)
    (e : capabilities.core.mask.narrow tb c pid m = ok R) : CellsBack tb R.2.1 := by
  unfold capabilities.core.mask.narrow at e
  simp only [lift, bind_tc_ok] at e
  have hi : (UScalar.cast .Usize pid).val = pid.val := cast_u32_usize pid
  have hil : (UScalar.cast .Usize pid).val < tb.val.length := by rw [hi]; exact lt_of_liveB hl
  rw [Slice.index_mut_usize, idx_eq tb _ hil] at e
  simp only [bind_tc_ok] at e
  have hs := shape_setMask tb (UScalar.cast .Usize pid) m hil
  have hb := narrow_loop_back P kd b tb pid m _ hi h64 _ c 0#usize 1#usize R (good_shape hs G)
    (by rw [liveB_shape hs]; exact hl) (acts_abs kd b tb _ c c _ ha
      (by rw [liveN_shape hs]; exact liveN_of_liveB hl)) (by simp) (by simp) (by simp; omega)
    (fun y k hk => ⟨k, by rw [← cell_shape hs]; exact hk, rfl⟩) e
  exact hb

theorem set_mask_holds_back (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base b' : Formal.Cap.St) (h h' : Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64)
    (gone : Std.Usize) (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h')) {p : Formal.Cap.Pid}
    {o : Formal.Cap.ObjRef} (hh : Formal.Cap.Holds (absI kd b' (tabs h') h'.ipc h'.clock) p o) :
    Formal.Cap.Holds (absI kd base (tabs h) h.ipc h.clock) p o := by
  unfold capabilities.core.mask.set_mask at e
  obtain ⟨bo, -, e⟩ := bind_ok_inv e
  split at e
  · simp only [lift, bind_tc_ok] at e
    obtain ⟨⟨g, s1, i⟩, es, e⟩ := bind_ok_inv e
    have hb := narrow_back P kd { base with ipc := ipcAbs base.ipc h.ipc (tabs h).length } (tabs h)
      h.clock pid m G h64 (liveB_of_acts hacts) hclk hacts _ es
    simp at e
    have ht : (tabs h') = s1 := by
      by_cases hg : 0 < g.val
      · rw [if_pos hg] at e
        obtain ⟨_, -, e⟩ := bind_ok_inv e
        obtain ⟨-, rfl⟩ := e; rfl
      · rw [if_neg hg] at e
        obtain ⟨-, rfl⟩ := e; rfl
    rw [ht] at hh
    exact holds_back kd _ _ _ _ _ _ hb hh
  · simp only [Result.ok.injEq, Prod.mk.injEq] at e; obtain ⟨-, rfl⟩ := e
    exact holds_back kd _ _ _ _ _ _ (fun y k hk => ⟨k, hk, rfl⟩) hh

/-- **A class mask change keeps holdings inside any policy the start obeyed.** -/
theorem set_mask_confined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base b' : Formal.Cap.St) (h h' : Held) (pid : Std.U32) (key : Std.Usize) (m : Std.U64)
    (gone : Std.Usize) (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (e : capabilities.core.mask.set_mask h pid key m = ok (gone, h'))
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop)
    (hin : ∀ p o, Formal.Cap.Holds (absI kd base (tabs h) h.ipc h.clock) p o → pas p o)
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hh : Formal.Cap.Holds (absI kd b' (tabs h') h'.ipc h'.clock) p o) : pas p o :=
  hin p o (set_mask_holds_back P kd base b' h h' pid key m gone G h64 hclk hacts e hh)

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.narrow_back
#print axioms NonosExtraction.CapCoreView.set_mask_holds_back
#print axioms NonosExtraction.CapCoreView.set_mask_confined
