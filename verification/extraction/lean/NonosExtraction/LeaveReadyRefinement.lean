/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A thread leave that does not close leaves a state fit for the next call
(F-6).** `leave_ready`: every `member::leave` of a thread the vectors hold
that returns `false` leaves a `Ready` state, the one the leave reaches
before it returns or closes (`leave_mid_ready`). The tables do not change;
`abandon` and `reset` keep `IpcShape` and the lengths (`abandon_shape`,
`reset_shape_any`); the leaving thread and the caller it owed run, and every
other thread keeps its state and its table (`abandon_ok`, `relTh_get`).
-/

import NonosExtraction.JoinReadyRefinement
import NonosExtraction.CapCoreLeaveInvRefinement
import NonosExtraction.CapCoreLeaveLastRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The state a leave reaches before it returns or closes is `Ready`. -/
theorem leave_mid_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h h1 : Held) (group tid : Std.U32) (v2 : alloc.vec.Vec Std.U32)
    (w : capabilities.core.waits.Waits) (i2 : Ipc)
    (R : Ready P kd base (tabs h) h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (ea : capabilities.core.outcome.abandon
      (memHeld h (h.members.set (UScalar.cast .Usize group) v2)) tid = ok h1)
    (er : capabilities.core.ipc.types.Ipc.reset h1.ipc tid = ok i2) (a1 : h1.tables = h.tables) :
    Ready P kd base (tabs (lvHeld h1 w i2 (i2.space.set (UScalar.cast .Usize tid)
      capabilities.core.ipc.types.NO_TABLE)))
      (lvHeld h1 w i2 (i2.space.set (UScalar.cast .Usize tid)
        capabilities.core.ipc.types.NO_TABLE)).ipc := by
  generalize hm : memHeld h (h.members.set (UScalar.cast .Usize group) v2) = hm0 at ea
  have Sm : IpcShape hm0.ipc := by rw [← hm]; exact R.shape
  have hmi : hm0.ipc = h.ipc := by rw [← hm]; rfl
  have htm : tid.val < hm0.ipc.th.val.length := by rw [hmi]; exact ht
  obtain ⟨-, -, -, b4, -, -, b7, -⟩ := abandon_ok hm0 h1 tid Sm htm ea
  have S1 : IpcShape h1.ipc := abandon_shape hm0 h1 tid Sm htm ea
  rw [hmi] at b4 b7
  have L1 : h1.ipc.th.val.length = h.ipc.th.val.length := by rw [b7, relTh_length]
  obtain ⟨S2, L2⟩ := reset_shape_any h1.ipc i2 tid S1 er
  have ht1 : tid.val < h1.ipc.th.val.length := by rw [L1]; exact ht
  obtain ⟨c1, c2, -⟩ := reset_ok2 h1.ipc tid i2 ht1 er
  have L : i2.th.val.length = h.ipc.th.val.length := by rw [L2, L1]; omega
  have htv : (UScalar.cast .Usize tid).val = tid.val := cast_u32_usize tid
  have hT : tabs (lvHeld h1 w i2 (i2.space.set (UScalar.cast .Usize tid)
      capabilities.core.ipc.types.NO_TABLE)) = tabs h := by
    show alloc.vec.Vec.deref h1.tables = alloc.vec.Vec.deref h.tables; rw [a1]
  rw [hT]
  refine ⟨R.good, space_set_shape i2 S2 _ _, ?_, fun q hq => R.past q ?_,
    fun q hq => R.rest q ?_, R.room, fun q x y a b c => ?_⟩
  · show i2.th.val.length ≤ 2 ^ 32
    rw [L]; exact R.len
  · show h.ipc.th.val.length ≤ q; rw [← L]; exact hq
  · show h.ipc.th.val.length ≤ q; rw [← L]; exact hq
  · change i2.th.val[q]? = some x at a
    change (i2.space.set (UScalar.cast .Usize tid) _).val[q]? = some y at b
    rw [c2] at a
    by_cases hq : q = tid.val
    · subst hq
      rw [List.getElem?_set_self ht1] at a; cases a
      simp [tAbs, Formal.Cap.TState.slot] at c
    rw [List.getElem?_set_ne (Ne.symm hq), b7] at a
    simp only [alloc.vec.Vec.set_val_eq] at b
    rw [List.getElem?_set_ne (by rw [htv]; exact Ne.symm hq), c1, b4] at b
    rcases relTh_get _ _ _ q x a with rfl | a'
    · simp [tAbs, Formal.Cap.TState.slot] at c
    · exact R.blk q x y a' b c

/-- **Every leave that does not close leaves a `Ready` state.** -/
theorem leave_ready (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (R : Ready P kd base (tabs h) h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hpair : ReplyPair (absI kd base h.tables h.ipc h.clock) tid.val)
    (hstep : capabilities.core.member.leave h group key tid = ok (false, h')) :
    Ready P kd base (tabs h') h'.ipc := by
  rcases leave_any kd base h h' group key tid R.shape ht R.room
    (fun q hq => ⟨R.past q hq, (R.rest q hq).2.2⟩) hpair false hstep with
    ⟨-, rfl⟩ | ⟨v2, h1, w, i2, ea, er, a1, -, -, ⟨-, rfl⟩ | ⟨hb, -⟩⟩
  · exact R
  · exact leave_mid_ready P kd base h h1 group tid v2 w i2 R ht ea er a1
  · cases hb

#print axioms leave_ready

end NonosExtraction.CapCoreView
