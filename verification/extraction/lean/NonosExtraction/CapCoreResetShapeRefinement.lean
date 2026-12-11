/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**`Ipc::reset` and a write of the table of a thread keep `IpcShape`.** `reset`
writes `none` or `Running` into the entries of one thread, and `leave` and
`close` write `NO_TABLE` into the table entry of one thread; neither changes a
length or names a thread.
-/

import NonosExtraction.CapCoreUnlinkShapeRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem reset_shape (ipc r : Ipc) (p : Std.U32) (S : IpcShape ipc)
    (hp : p.val < ipc.th.val.length)
    (e : capabilities.core.ipc.types.Ipc.reset ipc p = ok r) : IpcShape r := by
  obtain ⟨r1, r2, r3, r4, r5, r6⟩ := reset_ok2 ipc p r hp e
  have lth : r.th.val.length = ipc.th.val.length := by rw [r2, List.length_set]
  exact {
    space := by
      show r.th.val.length = r.space.val.length
      rw [lth, r1]; exact S.space
    inbox := by
      show r.th.val.length = r.inbox.val.length
      rw [lth, r3, List.length_set]; exact S.inbox
    reply := by
      show r.th.val.length = r.reply_to.val.length
      rw [lth, r4, List.length_set]; exact S.reply
    qheads := fun i q hq x hx => by
      show x.val < r.th.val.length
      rw [lth]; rw [r6] at hq; exact S.qheads i q hq x hx
    owed := fun k x hx => by
      show x.val < r.th.val.length
      rw [lth]; rw [r4, List.getElem?_set] at hx
      split at hx
      · split at hx <;> cases hx
      · exact S.owed k x hx
    next := by
      show r.th.val.length = r.next.val.length
      rw [lth, r5, List.length_set]; exact S.next
    qtails := fun i q hq x hx => by
      show x.val < r.th.val.length
      rw [lth]; rw [r6] at hq; exact S.qtails i q hq x hx
    links := fun k x hx => by
      show x.val < r.th.val.length
      rw [lth]; rw [r5, List.getElem?_set] at hx
      split at hx
      · split at hx <;> cases hx
      · exact S.links k x hx }

theorem space_set_shape (ipc : Ipc) (S : IpcShape ipc) (k : Std.Usize) (x : Std.U32) :
    IpcShape { ipc with space := ipc.space.set k x } := by
  exact {
    space := by
      show ipc.th.val.length = (ipc.space.set k x).val.length
      rw [alloc.vec.Vec.set_val_eq, List.length_set]; exact S.space
    inbox := S.inbox
    reply := S.reply
    qheads := S.qheads
    owed := S.owed
    next := S.next
    qtails := S.qtails
    links := S.links }

#print axioms reset_shape
#print axioms space_set_shape

end NonosExtraction.CapCoreView
