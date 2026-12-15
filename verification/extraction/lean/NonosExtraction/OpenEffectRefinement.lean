/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What `open` writes** (F-6), on the extracted code of
`src/capabilities/core/life.rs`. `open_effect`: an `open` of table `pid`
that returns puts the table `Table::new mask capacity` built at `pid`,
grows the tables with dead ones up to it and leaves the others; it resets
the IPC state of `pid` as `Ipc::reset` does, puts `pid` in its own group
and leaves the clock.
-/
import NonosExtraction.CapCoreThreadVecRefinement
import NonosExtraction.CapCoreLeaveRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem grown_ge {α : Type} (l : List α) (n : Nat) (x : α) (hn : n ≤ l.length) (q : Nat) :
    grown l n x q = l[q]? := by
  unfold grown; split
  · rfl
  · rw [if_neg (by omega)]; exact (List.getElem?_eq_none (by omega)).symm

theorem empty_clone : capabilities.core.types.Table.Insts.CoreCloneClone.clone
    capabilities.core.types.Table.EMPTY = ok capabilities.core.types.Table.EMPTY := by
  unfold capabilities.core.types.Table.Insts.CoreCloneClone.clone capabilities.core.types.Table.EMPTY
  simp [lift, alloc.vec.CloneVec.clone, Slice.clone, alloc.vec.Vec.new, List.clone, core.clone.impls.CloneBool.clone,
    core.clone.impls.CloneU64.clone]
  rfl

theorem open_effect (h h' : Held) (pid : Std.U32) (key : Std.Usize) (mask : Std.U64)
    (capacity : Std.Usize)
    (hstep : capabilities.core.life.open h pid key mask capacity = ok h') :
    (∃ T, capabilities.core.types.Table.new mask capacity = ok T ∧
      ∀ j, h'.tables.val[j]? = if j = pid.val then some T else
        grown h.tables.val (pid.val + 1) capabilities.core.types.Table.EMPTY j) ∧
    (∃ r, capabilities.core.ipc.types.Ipc.reset h.ipc pid = ok r ∧
      h'.ipc = { r with space := r.space.set (UScalar.cast .Usize pid) pid }) ∧
    h'.clock = h.clock := by
  unfold capabilities.core.life.open at hstep
  simp only [lift, bind_tc_ok] at hstep
  have hci : (UScalar.cast .Usize pid).val = pid.val := cast_u32_usize pid
  obtain ⟨⟨v, v1, v2⟩, ev, hstep⟩ := bind_ok_inv hstep
  have hv : ∀ j, v.val[j]? = grown h.tables.val (pid.val + 1) capabilities.core.types.Table.EMPTY j := by
    split at ev
    · rename_i hle
      obtain ⟨n, en, ev⟩ := bind_ok_inv ev
      obtain ⟨v3, e3, ev⟩ := bind_ok_inv ev
      obtain ⟨_, -, ev⟩ := bind_ok_inv ev
      obtain ⟨_, -, ev⟩ := bind_ok_inv ev
      simp only [Result.ok.injEq, Prod.mk.injEq] at ev; obtain ⟨rfl, -, -⟩ := ev
      have := UScalar.add_equiv (UScalar.cast .Usize pid) 1#usize
      rw [en] at this
      have hle' : h.tables.val.length ≤ (UScalar.cast .Usize pid).val := hle
      have hn : n.val = pid.val + 1 := by simp at this; omega
      rw [← hn]; exact resize_ok _ _ _ _ empty_clone (by omega) _ e3
    · rename_i hlt
      simp only [Result.ok.injEq, Prod.mk.injEq] at ev; obtain ⟨rfl, -, -⟩ := ev
      have : ¬ h.tables.val.length ≤ (UScalar.cast .Usize pid).val := hlt
      intro j; rw [grown_ge _ _ _ (by omega)]
  obtain ⟨T, eT, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b1⟩, e1, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b2⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b3⟩, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i2, er, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨_, b4⟩, e4, hstep⟩ := bind_ok_inv hstep
  obtain ⟨w, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨q, -, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at e1 e4
  obtain ⟨hl1, rfl⟩ := imu_ok_inv e1
  obtain ⟨-, rfl⟩ := imu_ok_inv e4
  injection hstep with hstep; subst hstep
  refine ⟨⟨T, eT, fun j => ?_⟩, ⟨i2, er, rfl⟩, rfl⟩
  simp only [alloc.vec.Vec.set]
  rw [hci] at hl1 ⊢
  rw [getElem?_set_nat _ _ _ _ hl1, hv]

theorem table_new_spec (mask : Std.U64) (capacity : Std.Usize) :
    capabilities.core.types.Table.new mask capacity ⦃ T =>
      T.live = true ∧ T.mask = mask ∧ ∀ x ∈ T.slots.val, x = none ⦄ := by
  unfold capabilities.core.types.Table.new
  split <;> step* <;> all_goals first | rfl | (simp_all [List.mem_replicate])

#print axioms NonosExtraction.SpaceMember.empty_clone
#print axioms NonosExtraction.SpaceMember.open_effect
#print axioms NonosExtraction.SpaceMember.table_new_spec
