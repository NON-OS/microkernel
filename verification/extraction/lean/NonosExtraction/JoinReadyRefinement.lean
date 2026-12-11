/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A thread join leaves a state fit for the next call (F-6).** `join_ready`:
every `member::join` that returns leaves a `Ready` state. The tables do not
change; `reset` keeps `IpcShape` for any thread (`reset_shape_any`) and
grows the vectors with running threads that name no table; the joining
thread runs, so it is blocked through no slot, and every other thread keeps
its state and its table. `ready_base`: `Ready` reads of the base only the
IPC state, which `joinBase` keeps but for `got`.
-/

import NonosExtraction.ReachShapeRefinement
import NonosExtraction.CapCoreLifeReadyRefinement
import NonosExtraction.JoinShapeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem ready_base {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {b b' : Formal.Cap.St}
    {t : Tables} {ipc : Ipc} (R : Ready P kd b t ipc) (hth : b'.ipc.th = b.ipc.th)
    (hsp : b'.ipc.space = b.ipc.space) (hin : b'.ipc.inbox = b.ipc.inbox)
    (hre : b'.ipc.replyTo = b.ipc.replyTo) : Ready P kd b' t ipc :=
  ⟨R.good, R.shape, R.len, fun q hq => by rw [hth]; exact R.past q hq,
    fun q hq => by rw [hsp, hin, hre]; exact R.rest q hq, R.room, R.blk⟩

/-- **Every `member::join` that returns leaves a `Ready` state.** -/
theorem join_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (R : Ready P kd base (tabs h) h.ipc)
    (hstep : capabilities.core.member.join h group key tid = ok h') :
    Ready P kd base (tabs h') h'.ipc := by
  rcases SpaceMember.join_shape h h' group key tid R.shape hstep with
    rfl | ⟨-, v2, i2, w1, -, hts, -, e5, rfl⟩
  · exact R
  obtain ⟨S2, L2⟩ := reset_shape_any h.ipc i2 tid R.shape e5
  obtain ⟨-, hth, hsp, -, -⟩ := reset_ok h.ipc tid R.shape i2 e5
  have htv : (UScalar.cast .Usize tid).val = tid.val := cast_u32_usize tid
  have mono : h.ipc.th.val.length ≤ i2.th.val.length := by rw [L2]; omega
  have hT : tabs (joinHeld h (h.members.set (UScalar.cast .Usize group) v2) w1 i2
      (i2.space.set (UScalar.cast .Usize tid) group)) = tabs h := rfl
  rw [hT]
  refine ⟨R.good, space_set_shape i2 S2 _ _, ?_, fun q hq => R.past q ?_,
    fun q hq => R.rest q ?_, R.room, fun q x y a b c => ?_⟩
  · show i2.th.val.length ≤ 2 ^ 32
    rw [L2]; have := tid.hBounds; simp [UScalarTy.numBits] at this; have := R.len; omega
  · exact Nat.le_trans mono hq
  · exact Nat.le_trans mono hq
  · change i2.th.val[q]? = some x at a
    change (i2.space.set (UScalar.cast .Usize tid) group).val[q]? = some y at b
    rw [hth q] at a
    by_cases hq : q = tid.val
    · rw [if_pos hq] at a; cases a; simp [tAbs, Formal.Cap.TState.slot] at c
    rw [if_neg hq] at a
    simp only [alloc.vec.Vec.set_val_eq] at b
    rw [List.getElem?_set_ne (by rw [htv]; exact Ne.symm hq), hsp q] at b
    unfold grown at a b
    by_cases hl : q < h.ipc.th.val.length
    · rw [if_pos hl] at a
      have hl' : q < h.ipc.space.val.length := by have := R.shape.space; simp at this; omega
      rw [if_pos hl'] at b
      exact R.blk q x y a b c
    · rw [if_neg hl] at a
      split at a
      · cases a; simp [tAbs, Formal.Cap.TState.slot] at c
      · cases a

#print axioms join_ready

end NonosExtraction.CapCoreView
