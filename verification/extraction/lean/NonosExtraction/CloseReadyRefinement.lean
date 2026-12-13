/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A process close leaves a state fit for the next call (F-6).**
`close_ready`: every `life::close` that returns leaves a `Ready` state,
under the premises the Delete loop needs (the caller acts, the clock has
room for every slot, `IpcInv`). The loop keeps the tables `Good` and
empties every slot of the closed table, so emptying the row keeps them
`Good` (`kill_good`); the wake, the release of the caller owed a reply, the
reset of the closed thread and its space slot keep `IpcShape` and the
lengths, and every thread still blocked keeps its state and its table.
-/

import NonosExtraction.EmptyRowRefinement
import NonosExtraction.CloseWakeRefinement
import NonosExtraction.ReachShapeRefinement
import NonosExtraction.CapCoreLifeReadyRefinement
import NonosExtraction.CapCoreCloseRefinesRefinement
import NonosExtraction.CapCoreLeaveLastRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- **Every `life::close` that returns leaves a `Ready` state.** -/
theorem close_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (pid : Std.U32) (key : Std.Usize) (R : Ready P kd base (tabs h) h.ipc)
    (hp : pid.val < h.ipc.th.val.length) (h64 : System.Platform.numBits = 64)
    (hclk : h.clock.val + 4096 ≤ U64.max)
    (J : Formal.Cap.IpcInv P (absI kd base h.tables h.ipc h.clock))
    (hacts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) pid.val)
    (hstep : capabilities.core.life.close h pid key = ok h') :
    Ready P kd base (tabs h') h'.ipc := by
  unfold capabilities.core.life.close at hstep
  simp only [lift, bind_tc_ok] at hstep
  obtain ⟨b, eo, hstep⟩ := bind_ok_inv hstep
  cases b
  · simp at hstep; rw [← hstep]; exact R
  simp only [if_true] at hstep
  have hlv := owned_live h pid key eo
  have hreach : Reached P kd (absI kd base h.tables h.ipc h.clock) h.tables h.clock pid.val :=
    ⟨_, DelChain.refl _, rfl, hacts, (cancelGone_self J).symm, rfl⟩
  obtain ⟨Rl, eR, -, -, -, -, -, o6, -, G', sr, -, hcells, -⟩ := WP.spec_imp_exists
    (close_loop_spec P kd (absI kd base h.tables h.ipc h.clock) h pid (UScalar.cast .Usize pid)
      (cast_u32_usize pid) h64 h 1#usize rfl (rows_refl _) R.good hlv (by simp) (by simp) (cell_zero h.tables pid)
      (by simp; omega) hreach)
  rw [eR] at hstep
  obtain ⟨v, v1, v2, o, q, w, i1, n, i2⟩ := Rl
  simp only [bind_tc_ok] at hstep
  simp only at o6 G' sr hcells
  subst o6
  obtain ⟨⟨w0, i3⟩, ec, hstep⟩ := bind_ok_inv hstep
  have ec' : capabilities.core.ipc.cancel.cancel_gone v h.ipc = ok (w0, i3) := ec
  obtain ⟨cs, -, -, clen, cth⟩ := cancel_gone_ok v h.ipc w0 i3 R.len ec'
  have S3 := cancel_gone_shape v h.ipc w0 i3 R.shape ec'
  have hp3 : pid.val < i3.th.val.length := by rw [clen]; exact hp
  obtain ⟨i4, er, hstep⟩ := bind_ok_inv hstep
  rw [reach_noop i3 pid hp3] at er; injection er with er; subst er
  have hci : (UScalar.cast .Usize pid).val = pid.val := cast_u32_usize pid
  obtain ⟨⟨r0, rb⟩, eim, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at eim
  obtain ⟨hrl, rbe⟩ := imu_ok_inv eim
  subst rbe
  obtain ⟨v3, ev3, hstep⟩ := bind_ok_inv hstep
  obtain ⟨i5, er5, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨s5, sb⟩, esp, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at esp
  obtain ⟨-, sbe⟩ := imu_ok_inv esp
  subst sbe
  obtain ⟨w1, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨⟨t5, tb⟩, et, hstep⟩ := bind_ok_inv hstep
  simp only [alloc.vec.Vec.index_mut_slice_index] at et
  obtain ⟨htl, tbe⟩ := imu_ok_inv et
  subst tbe
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨_, -, hstep⟩ := bind_ok_inv hstep
  obtain ⟨q1, -, hstep⟩ := bind_ok_inv hstep
  injection hstep with hh'
  subst hh'
  have hv3 := wake_th i3.th v3 r0 ev3
  have S4 :=
    shape_th (ipcShape_reply S3 (UScalar.cast .Usize pid) none (fun _ h => by cases h)) v3 hv3.1
  have hp4 : pid.val < v3.val.length := by rw [hv3.1]; exact hp3
  obtain ⟨S5, -⟩ := reset_shape_any _ i5 pid S4 er5
  obtain ⟨r1, r2, -⟩ := reset_ok2 _ pid i5 hp4 er5
  have Lth : i5.th.val.length = h.ipc.th.val.length := by rw [r2, List.length_set, hv3.1, clen]
  have hT : Slice.length (alloc.vec.Vec.deref (v.set (UScalar.cast .Usize pid)
      capabilities.core.types.Table.EMPTY)) = Slice.length (tabs h) := by
    show (v.set _ _).val.length = h.tables.val.length
    rw [alloc.vec.Vec.set_val_eq, List.length_set]; exact rows_len sr
  refine ⟨kill_good (i := pid.val) ?_ ?_ G', space_set_shape i5 S5 _ _, ?_,
    fun q hq => R.past q ?_, fun q hq => ?_, ?_, fun q x y a b c => ?_⟩
  · show (v.set _ _).val = v.val.set _ _
    rw [alloc.vec.Vec.set_val_eq, hci]
  · intro y hy
    have : y = ⟨pid, y.handle⟩ := by
      cases y with
      | mk yp yh => simp only at hy ⊢; rw [UScalar.val_eq_imp yp pid hy]
    rw [this]; exact hcells _
  · show i5.th.val.length ≤ 2 ^ 32; rw [Lth]; exact R.len
  · show h.ipc.th.val.length ≤ q; rw [← Lth]; exact hq
  · show _ ∧ _ ∧ _
    dsimp only [tabs]; rw [hT]
    exact R.rest q (by show h.ipc.th.val.length ≤ q; rw [← Lth]; exact hq)
  · show Slice.length _ ≤ _; dsimp only [tabs]; rw [hT]; exact R.room
  · change i5.th.val[q]? = some x at a
    change (i5.space.set (UScalar.cast .Usize pid) _).val[q]? = some y at b
    dsimp only [tabs]; rw [hT]
    by_cases hq : q = pid.val
    · rw [r2, hq, List.getElem?_set_self hp4] at a; cases a
      simp [tAbs, Formal.Cap.TState.slot] at c
    rw [alloc.vec.Vec.set_val_eq, List.getElem?_set_ne (by rw [hci]; exact Ne.symm hq), r1] at b
    simp only at b; rw [cs] at b
    exact close_blk _ _ _ _ _ _ _ _ hp4 r2 hv3.2 cth R.blk q x y a b c

end NonosExtraction.CapCoreView
