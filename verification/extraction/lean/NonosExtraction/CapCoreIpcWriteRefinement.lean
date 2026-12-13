/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC writes in the abstraction.** `absI_tick`: the whole abstract state
after IPC writes and a clock tick. `ipcAbs_th`, `ipcAbs_inbox`,
`ipcAbs_reply`: writing one entry of a kernel IPC vector writes the same
entry of the abstraction. `setF_self`, and `ipcShape_th`: writing the
state of one thread keeps `IpcShape`.
-/

import NonosExtraction.CapCoreIpcQueueRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

namespace NonosExtraction.CapCoreView

/-- The whole abstract state after IPC writes and a clock tick. -/
theorem absI_tick (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St) (t : Tables)
    (ipc ipc' : Ipc) (clock n : Std.U64) (hn : n.val = clock.val + 1) :
    absI kd base t ipc' n =
      { absI kd base t ipc clock with ipc := ipcAbs base.ipc ipc' t.length }.tick := by
  unfold absI abs Formal.Cap.St.tick; simp only [hn]

theorem ipcAbs_th (b : Formal.Cap.Ipc) (ipc : Ipc) (m : Nat) (i : Std.Usize) (x : TSt)
    (hi : i.val < ipc.th.length) :
    ipcAbs b { ipc with th := ipc.th.set i x } m =
      { ipcAbs b ipc m with th := Formal.Cap.setF (ipcAbs b ipc m).th i.val (tAbs x) } := by
  unfold ipcAbs; simp only [alloc.vec.Vec.set]; congr 1; funext p
  unfold Formal.Cap.setF; rw [getElem?_set_nat _ _ _ _ hi]; by_cases hp : p = i.val <;> simp [hp]

theorem ipcAbs_inbox (b : Formal.Cap.Ipc) (ipc : Ipc) (m : Nat) (i : Std.Usize)
    (x : Option capabilities.core.ipc.types.Delivered) (hi : i.val < ipc.inbox.length) :
    ipcAbs b { ipc with inbox := ipc.inbox.set i x } m =
      { ipcAbs b ipc m with inbox := Formal.Cap.setF (ipcAbs b ipc m).inbox i.val (x.map dAbs) } := by
  unfold ipcAbs; simp only [alloc.vec.Vec.set]; congr 1; funext p
  unfold Formal.Cap.setF; rw [getElem?_set_nat _ _ _ _ hi]; by_cases hp : p = i.val <;> simp [hp]

theorem ipcAbs_reply (b : Formal.Cap.Ipc) (ipc : Ipc) (m : Nat) (i : Std.Usize) (x : Option Std.U32)
    (hi : i.val < ipc.reply_to.length) :
    ipcAbs b { ipc with reply_to := ipc.reply_to.set i x } m =
      { ipcAbs b ipc m with replyTo := Formal.Cap.setF (ipcAbs b ipc m).replyTo i.val (x.map (·.val)) } := by
  unfold ipcAbs; simp only [alloc.vec.Vec.set]; congr 1; funext p
  unfold Formal.Cap.setF; rw [getElem?_set_nat _ _ _ _ hi]; by_cases hp : p = i.val <;> simp [hp]

theorem setF_self {α β : Type} [DecidableEq α] (f : α → β) (a : α) :
    Formal.Cap.setF f a (f a) = f := by
  funext x; unfold Formal.Cap.setF; by_cases hx : x = a <;> simp [hx]

/-- Writing the state of one thread keeps `IpcShape`. -/
theorem ipcShape_th {ipc : Ipc} (S : IpcShape ipc) (i : Std.Usize) (x : TSt) :
    IpcShape { ipc with th := ipc.th.set i x } where
  space := by simpa [alloc.vec.Vec.set] using S.space
  inbox := by simpa [alloc.vec.Vec.set] using S.inbox
  reply := by simpa [alloc.vec.Vec.set] using S.reply
  qheads := fun i q h => by simpa [alloc.vec.Vec.set] using S.qheads i q h
  owed := fun p q h => by simpa [alloc.vec.Vec.set] using S.owed p q h
  next := by simpa [alloc.vec.Vec.set] using S.next
  qtails := fun i q h => by simpa [alloc.vec.Vec.set] using S.qtails i q h
  links := fun p y h => by simpa [alloc.vec.Vec.set] using S.links p y h

end NonosExtraction.CapCoreView
