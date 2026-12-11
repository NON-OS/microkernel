/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What a close changes comes from the closed table.** `FromPid t0 t pid`:
every cell of `t` that differs from `t0` is in table `pid`, or held at the
start a capability whose parent was in table `pid`. One Delete of a slot
of table `pid` keeps it (`fromPid_step`), so the Delete loop of `close`
does (`close_loop_pred`), and so does the whole `close`, which then
empties table `pid` (`close_from`, src/capabilities/core/life.rs, as
Aeneas extracted it). The premises are those of `close_loop_back`.
-/
import NonosExtraction.CloseLoopPredRefinement
import NonosExtraction.CloseHoldsRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

def FromPid (t0 t : Tables) (pid : Std.U32) : Prop :=
  ∀ y, cell t y ≠ cell t0 y →
    y.pid = pid ∨ ∃ k0 fr, cell t0 y = some k0 ∧ k0.parent = some fr ∧ fr.pid = pid

theorem fromPid_step (t0 t t' : Tables) (pid : Std.U32) (h : FromPid t0 t pid)
    (hd : DelStep pid t t') : FromPid t0 t' pid := by
  obtain ⟨x, p, hx, hc⟩ := hd
  intro y hy
  by_cases hyt : cell t y = cell t0 y
  · rw [hc y] at hy
    split at hy
    · rename_i hyx; exact Or.inl (by rw [hyx, hx])
    · rw [hyt] at hy
      cases e : cell t0 y with
      | none => rw [e] at hy; exact absurd rfl hy
      | some k0 =>
        rw [e] at hy
        simp only [Option.map_some, ne_eq, Option.some.injEq] at hy
        unfold repoint at hy
        split at hy
        · rename_i hpar; exact Or.inr ⟨k0, x, rfl, hpar, hx⟩
        · exact absurd rfl hy
  · exact h y hyt

theorem cellsBack_step (t0 t t' : Tables) (pid : Std.U32) (h : CellsBack t0 t)
    (hd : DelStep pid t t') : CellsBack t0 t' := by
  obtain ⟨x, p, -, hc⟩ := hd
  intro y k hk
  rw [hc] at hk
  split at hk
  · cases hk
  · obtain ⟨k1, hk1, rfl⟩ := Option.map_eq_some_iff.mp hk
    obtain ⟨k0, hk0, e0⟩ := h y k1 hk1
    exact ⟨k0, hk0, by unfold repoint; split <;> exact e0⟩

theorem close_from (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (pid : Std.U32) (key : Std.Usize) (G : Good P kd h.tables)
    (h64 : System.Platform.numBits = 64) (hclk : h.clock.val + 4096 ≤ U64.max)
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hstep : capabilities.core.life.close h pid key = ok h') :
    FromPid h.tables h'.tables pid ∧ CellsBack h.tables h'.tables := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; subst hstep
    exact ⟨fun y hy => absurd rfl hy, fun y k hk => ⟨k, hk, rfl⟩⟩
  simp only [if_true] at hstep
  have hlv := owned_live h pid key eo
  obtain ⟨R, eR, hstep⟩ := bind_ok_inv hstep
  have hb := close_loop_pred P kd { base with ipc := ipcAbs base.ipc h.ipc h.tables.length }
    pid (fun t => FromPid h.tables t pid ∧ CellsBack h.tables t)
    (fun t t' hq hd => ⟨fromPid_step _ _ _ _ hq.1 hd, cellsBack_step _ _ _ _ hq.2 hd⟩)
    _ (cast_u32_usize pid) h64 h 1#usize R G hlv hacts (by simp) (by simp) (by simp; omega)
    ⟨fun y hy => absurd rfl hy, fun y k hk => ⟨k, hk, rfl⟩⟩ eR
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
  refine ⟨?_, cellsBack_trans hb.2 (cellsBack_set_empty v _ hil)⟩
  have hci : (UScalar.cast .Usize pid).val = pid.val := cast_u32_usize pid
  intro y hy
  by_cases hq : y.pid = pid
  · exact Or.inl hq
  · have hne : y.pid.val ≠ (UScalar.cast .Usize pid).val := by
      rw [hci]; intro e; exact hq (UScalar.eq_of_val_eq e)
    have hsame : cell (v.set (UScalar.cast .Usize pid) capabilities.core.types.Table.EMPTY) y =
        cell v y := by
      unfold cell; rw [alloc.vec.Vec.set_val_eq, List.getElem?_set_ne (Ne.symm hne)]
    exact hb.1 y (by rw [← hsame]; exact hy)

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.fromPid_step
#print axioms NonosExtraction.CapCoreView.close_from
