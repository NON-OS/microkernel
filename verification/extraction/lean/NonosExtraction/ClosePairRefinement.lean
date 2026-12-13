/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A close in two paired runs (F-7).** `close_refines` names the labels of
a close by the owner: a chain of `.delete pid h` (`DelChain`), then
`.exit pid`, all taken by `pid`. `fresh_exit`: the exit of a process makes
no fresh process stale. `Closed`: the premises of `close_refines` and the
call, which changes the state, as a close in `Runs` does.
`close_paired_left` and `close_paired_right`: a close by a process outside
`D` extends one of two paired runs, with no premise on fresh processes.
-/

import NonosExtraction.CapCoreCloseExitRefinement
import NonosExtraction.CapCoreDelChainRefinement

open Aeneas Aeneas.Std Result NonosExtraction.CapCoreView Formal.Cap nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.ClosePair

theorem fresh_exit {P : Formal.Cap.Plat} {s s' : St} {p q : Pid}
    (d : StepAs P s s' (.exit p)) (f : Fresh s q) : Fresh s' q := by
  obtain ⟨st, e⟩ := d
  cases e
  refine ⟨f.1, ?_⟩
  rw [maskOf_exit]
  split
  · rfl
  · exact f.2

/-- A `close` call with the premises of `close_refines`, which changes the state. -/
structure Closed (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : St)
    (h : Held) (pid : Std.U32) (key : Std.Usize) (h' : Held) : Prop where
  shape : IpcShape h.ipc
  len : h.ipc.th.val.length ≤ 2 ^ 32
  pid_lt : pid.val < h.ipc.th.val.length
  room : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val
  past : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running ∧ base.ipc.replyTo q = none
  blk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
    (tAbs x).slot ≠ none → spaceAbs h.tables.length q y = y.val
  good : Good P kd h.tables
  w64 : System.Platform.numBits = 64
  clk : h.clock.val + 4096 ≤ U64.max
  inv : IpcInv P (absI kd base h.tables h.ipc h.clock)
  acts : Acts (absI kd base h.tables h.ipc h.clock) pid.val
  own : ∀ u, (absI kd base h.tables h.ipc h.clock).ipc.space u = pid.val → u = pid.val
  inbox : (absI kd base h.tables h.ipc h.clock).ipc.inbox pid.val = none
  call : capabilities.core.life.close h pid key = ok h'
  moved : h' ≠ h

section
variable {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} (D : Pid → Prop)
  {base : St} {h h' : Held} {pid : Std.U32} {key : Std.Usize}

theorem closed_does (C : Closed P kd base h pid key h') :
    ∃ s, DelChain P pid.val (absI kd base h.tables h.ipc h.clock) s ∧
      StepAs P s (absI kd (closeBase base pid.val) h'.tables h'.ipc h'.clock) (.exit pid.val) := by
  rcases close_refines P kd base h h' pid key C.shape C.len C.pid_lt C.room C.past C.blk C.good
    C.w64 C.clk C.inv C.acts C.own C.inbox C.call with e | r
  · exact absurd e C.moved
  · exact r

/-- **A close by a process outside `D` extends the first of two paired runs.** -/
theorem close_paired_left {s0 t0 t1 : St}
    (r : Paired P D s0 t0 (absI kd base h.tables h.ipc h.clock) t1)
    (C : Closed P kd base h pid key h') (hout : ¬ D pid.val) :
    Paired P D s0 t0 (absI kd (closeBase base pid.val) h'.tables h'.ipc h'.clock) t1 := by
  obtain ⟨s, hst, hstep⟩ := closed_does C
  exact Paired.left_as (Paired.left_chain r hst hout) hstep hout (fun _ _ f => fresh_exit hstep f)

/-- **A close by a process outside `D` extends the second of two paired runs.** -/
theorem close_paired_right {s0 t0 s1 : St}
    (r : Paired P D s0 t0 s1 (absI kd base h.tables h.ipc h.clock))
    (C : Closed P kd base h pid key h') (hout : ¬ D pid.val) :
    Paired P D s0 t0 s1 (absI kd (closeBase base pid.val) h'.tables h'.ipc h'.clock) := by
  obtain ⟨s, hst, hstep⟩ := closed_does C
  exact Paired.right_as (Paired.right_chain r hst hout) hstep hout (fun _ _ f => fresh_exit hstep f)
end

#print axioms fresh_exit
#print axioms closed_does
#print axioms close_paired_left
#print axioms close_paired_right

end NonosExtraction.ClosePair
