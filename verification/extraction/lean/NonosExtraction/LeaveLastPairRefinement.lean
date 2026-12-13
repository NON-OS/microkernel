/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The last member leave in two paired runs (F-7).** `leave_last_as`
names its labels: `.threadLeave tid`, taken by the group, a chain of
`.delete group` and `.exit group`. `fresh_threadLeave`: a thread leave
makes no fresh process stale. `LeftLast`: the premises of
`leave_last_refines` and the call. `leave_last_paired_left` and
`leave_last_paired_right`: the last leave of a group outside `D` extends
one of two paired runs, with no premise on fresh processes.
-/

import NonosExtraction.LeaveLastAsRefinement
import NonosExtraction.ClosePairRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.LeaveLastPair

theorem fresh_threadLeave {P : Formal.Cap.Plat} {s s' : St} {t q : Pid}
    (d : StepAs P s s' (.threadLeave t)) (f : Fresh s q) : Fresh s' q := by
  obtain ⟨st, e⟩ := d
  cases e <;>
  · refine ⟨?_, f.2⟩
    show setF _ t t q = q
    unfold setF
    split
    · rename_i hq; exact hq.symm
    · exact f.1

/-- A last member `leave` with the premises of `leave_last_refines`. -/
structure LeftLast (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : St)
    (h : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (h' : Held) : Prop where
  shape : IpcShape h.ipc
  len : h.ipc.th.val.length ≤ 2 ^ 32
  tid_lt : tid.val < h.ipc.th.val.length
  group_lt : group.val < h.ipc.th.val.length
  room : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val
  past : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none
  blk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
    (tAbs x).slot ≠ none → spaceAbs h.tables.length q y = y.val
  good : Good P kd h.tables
  w64 : System.Platform.numBits = 64
  clk : h.clock.val + 4096 ≤ U64.max
  inv : Inv P (absI kd base h.tables h.ipc h.clock)
  ipc : IpcInv P (absI kd base h.tables h.ipc h.clock)
  space : (absI kd base h.tables h.ipc h.clock).ipc.space tid.val = group.val
  live : (absI kd base h.tables h.ipc h.clock).maskOf group.val ≠ none
  lead : tid.val ≠ group.val →
    (absI kd base h.tables h.ipc h.clock).ipc.th group.val = .running ∧
    (absI kd base h.tables h.ipc h.clock).ipc.space group.val = group.val
  own : ∀ u, (absI kd base h.tables h.ipc h.clock).ipc.space u = group.val →
    u = group.val ∨ u = tid.val
  inbox : tid.val ≠ group.val → (absI kd base h.tables h.ipc h.clock).ipc.inbox group.val = none
  call : capabilities.core.member.leave h group key tid = ok (true, h')

section
variable {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} (D : Pid → Prop)
  {base : St} {h h' : Held} {group : Std.U32} {key : Std.Usize} {tid : Std.U32}

theorem left_last_does (L : LeftLast P kd base h group key tid h') :
    ∃ s, StepAs P (absI kd base h.tables h.ipc h.clock)
        (threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val) (.threadLeave tid.val) ∧
      DelChain P group.val (threadLeavePost (absI kd base h.tables h.ipc h.clock) tid.val) s ∧
      StepAs P s (absI kd (closeBase (leaveBase base tid.val) group.val) h'.tables h'.ipc h'.clock)
        (.exit group.val) :=
  leave_last_as P kd base h h' group key tid L.shape L.len L.tid_lt L.group_lt L.room L.past L.blk
    L.good L.w64 L.clk L.inv L.ipc L.space L.live L.lead L.own L.inbox L.call

/-- **The last leave of a group outside `D` extends the first of two paired runs.** -/
theorem leave_last_paired_left {s0 t0 t1 : St}
    (r : Paired P D s0 t0 (absI kd base h.tables h.ipc h.clock) t1)
    (L : LeftLast P kd base h group key tid h') (hout : ¬ D group.val) :
    Paired P D s0 t0
      (absI kd (closeBase (leaveBase base tid.val) group.val) h'.tables h'.ipc h'.clock) t1 := by
  obtain ⟨s, h1, hc, he⟩ := left_last_does L
  have ha : ¬ D ((absI kd base h.tables h.ipc h.clock).ipc.space tid.val) := by
    rw [L.space]; exact hout
  have r1 := Paired.left_as r h1 ha
    (fun _ _ f => fresh_threadLeave h1 f)
  exact Paired.left_as (Paired.left_chain r1 hc hout) he hout (fun _ _ f => ClosePair.fresh_exit he f)

/-- **The last leave of a group outside `D` extends the second of two paired runs.** -/
theorem leave_last_paired_right {s0 t0 s1 : St}
    (r : Paired P D s0 t0 s1 (absI kd base h.tables h.ipc h.clock))
    (L : LeftLast P kd base h group key tid h') (hout : ¬ D group.val) :
    Paired P D s0 t0 s1
      (absI kd (closeBase (leaveBase base tid.val) group.val) h'.tables h'.ipc h'.clock) := by
  obtain ⟨s, h1, hc, he⟩ := left_last_does L
  have ha : ¬ D ((absI kd base h.tables h.ipc h.clock).ipc.space tid.val) := by
    rw [L.space]; exact hout
  have r1 := Paired.right_as r h1 ha
    (fun _ _ f => fresh_threadLeave h1 f)
  exact Paired.right_as (Paired.right_chain r1 hc hout) he hout (fun _ _ f => ClosePair.fresh_exit he f)
end

#print axioms fresh_threadLeave
#print axioms left_last_does
#print axioms leave_last_paired_left
#print axioms leave_last_paired_right

end NonosExtraction.LeaveLastPair
