/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A close leaves no holding there was not.** `holds_back`: when tables
`t` keep `CellsBack` of `t0`, every holding of `abs` of `t` is one of `abs`
of `t0`. `close_holds_back`: after `life::close`
(src/capabilities/core/life.rs), as Aeneas extracted it, every holding is
one there was before: the Delete loop keeps `CellsBack`
(`close_loop_back`) and the close then empties the table of the process.
`close_confined`: so holdings stay inside any policy the start obeyed,
with no transfer closure needed. The premises are those of
`close_loop_back`.
-/
import NonosExtraction.CloseBackRefinement
import NonosExtraction.CapCoreClosePostRefinement
import Formal.Cap.Confine
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

theorem holds_back (kd : Std.U8 → Formal.Cap.Kind) (b b0 : Formal.Cap.St) (t t0 : Tables)
    (c c0 : Std.U64) (hb : CellsBack t0 t) {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hh : Formal.Cap.Holds (abs kd b t c) p o) : Formal.Cap.Holds (abs kd b0 t0 c0) p o := by
  obtain ⟨hd, k, hk, ho⟩ := hh
  rw [lookup_abs] at hk
  unfold cellN at hk
  split at hk
  · rename_i hp
    split at hk
    · rename_i hhd
      obtain ⟨kk, hkk, rfl⟩ := Option.map_eq_some_iff.mp hk
      obtain ⟨k0, hk0, hob⟩ := hb _ kk hkk
      refine ⟨hd, absCap kd k0, ?_, ?_⟩
      · rw [lookup_abs]; unfold cellN; rw [dif_pos hp, dif_pos hhd, hk0]; rfl
      · rw [← ho]; show k0.object.val = kk.object.val; rw [hob]
    · cases hk
  · cases hk

theorem cellsBack_trans {t0 t1 t2 : Tables} (h1 : CellsBack t0 t1) (h2 : CellsBack t1 t2) :
    CellsBack t0 t2 := by
  intro y k hk
  obtain ⟨k1, hk1, e1⟩ := h2 y k hk
  obtain ⟨k0, hk0, e0⟩ := h1 y k1 hk1
  exact ⟨k0, hk0, e1.trans e0⟩

theorem cellsBack_set_empty (t : Tables) (i : Std.Usize) (hi : i.val < t.val.length) :
    CellsBack t (t.set i capabilities.core.types.Table.EMPTY) := by
  intro y k hk
  refine ⟨k, ?_, rfl⟩
  unfold cell at hk ⊢
  rw [Slice.set_val_eq] at hk
  by_cases hq : y.pid.val = i.val
  · rw [hq, List.getElem?_set_self hi] at hk
    simp [capabilities.core.types.Table.EMPTY] at hk
  · rw [List.getElem?_set_ne (Ne.symm hq)] at hk; exact hk

theorem close_holds_back (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base base' : Formal.Cap.St) (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hstep : capabilities.core.life.close h pid key = ok h') {p : Formal.Cap.Pid}
    {o : Formal.Cap.ObjRef} (hh : Formal.Cap.Holds (absI kd base' h'.tables h'.ipc h'.clock) p o) :
    Formal.Cap.Holds (absI kd base h.tables h.ipc h.clock) p o := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; subst hstep; exact holds_back kd _ _ _ _ _ _ (fun y k hk => ⟨k, hk, rfl⟩) hh
  simp only [if_true] at hstep
  have hlv := owned_live h pid key eo
  obtain ⟨R, eR, hstep⟩ := bind_ok_inv hstep
  have hb := close_loop_back P kd { base with ipc := ipcAbs base.ipc h.ipc h.tables.length }
    h.tables pid _ (cast_u32_usize pid) h64 h 1#usize R G hlv hacts (by simp) (by simp)
    (by simp; omega) (fun y k hk => ⟨k, hk, rfl⟩) eR
  obtain ⟨v, v1, v2, o', q, w, i1, n, i2⟩ := R
  simp only at hstep hb
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, rb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, sb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, tb⟩, et, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, ob⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, mb⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at et
  obtain ⟨hil, rfl⟩ := imu_ok_inv et
  injection hstep with hh'
  subst hh'
  exact holds_back kd _ _ _ _ _ _ (cellsBack_trans hb (cellsBack_set_empty v _ hil)) hh

/-- **A close keeps holdings inside any policy the start obeyed.** -/
theorem close_confined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base base' : Formal.Cap.St) (h h' : Held) (pid : Std.U32) (key : Std.Usize)
    (G : Good P kd h.tables) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hstep : capabilities.core.life.close h pid key = ok h')
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop)
    (hin : ∀ p o, Formal.Cap.Holds (absI kd base h.tables h.ipc h.clock) p o → pas p o)
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hh : Formal.Cap.Holds (absI kd base' h'.tables h'.ipc h'.clock) p o) : pas p o :=
  hin p o (close_holds_back P kd base base' h h' pid key G h64 hclk hacts hstep hh)

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.holds_back
#print axioms NonosExtraction.CapCoreView.cellsBack_set_empty
#print axioms NonosExtraction.CapCoreView.close_holds_back
#print axioms NonosExtraction.CapCoreView.close_confined
