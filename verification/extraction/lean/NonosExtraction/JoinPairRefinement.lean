/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Thread joins in two paired runs (F-7).** `join_refines` names the label
of a join that changes the state (`.threadJoin group tid`, taken by the
group). `Joined`: the premises of `join_refines_held` for one such join.
`join_paired_left` and `join_paired_right`: a join by a group outside `D`
extends one of two paired runs; `join_paired_both`: the same join by a
member of `D`, in two kernel states, extends both. So thread joins are
steps of the runs `Formal.Cap.noninterference` speaks of.
-/

import NonosExtraction.JoinFreshRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- A join that changes the kernel state, with the premises of `join_refines_held`. -/
structure Joined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32) (h' : Held) : Prop where
  shape : IpcShape h.ipc
  past : ∀ p, h.ipc.th.length ≤ p → base.ipc.th p = .running ∧
    base.ipc.space p = spaceAbs h.tables.length p capabilities.core.ipc.types.NO_TABLE ∧
    base.ipc.inbox p = none ∧ base.ipc.replyTo p = none
  room : h.tables.length ≤ capabilities.core.ipc.types.NO_TABLE.val
  free : ¬ PidFresh.Holds h.tables tid
  idle : JoinFresh.SpaceIdle h.ipc tid
  acts : Formal.Cap.Acts (absI kd base h.tables h.ipc h.clock) group.val
  join : capabilities.core.member.join h group key tid = ok h'
  moved : h' ≠ h

theorem join_does {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} {base : Formal.Cap.St}
    {h h' : Held} {group tid : Std.U32} {key : Std.Usize} (J : Joined P kd base h group key tid h') :
    Formal.Cap.StepAs P (absI kd base h.tables h.ipc h.clock)
      (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock) (.threadJoin group.val tid.val) :=
  (JoinFresh.join_refines_held P kd base h h' group key tid J.shape J.past J.room J.free J.idle
    J.acts J.join).resolve_left J.moved

section
variable {P : Formal.Cap.Plat} {kd : Std.U8 → Formal.Cap.Kind} (D : Formal.Cap.Pid → Prop)
    {group tid : Std.U32}

/-- **A join by a group outside `D` extends the first of two paired runs.** -/
theorem join_paired_left {base s0 t0 t1 : Formal.Cap.St} {h h' : Held} {key : Std.Usize}
    (r : Formal.Cap.Paired P D s0 t0 (absI kd base h.tables h.ipc h.clock) t1)
    (J : Joined P kd base h group key tid h') (hout : ¬ D group.val)
    (N : ∀ q, D q → Formal.Cap.Fresh (absI kd base h.tables h.ipc h.clock) q →
      Formal.Cap.Fresh (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock) q) :
    Formal.Cap.Paired P D s0 t0 (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock) t1 :=
  Formal.Cap.Paired.left_as r (join_does J) hout N

/-- **A join by a group outside `D` extends the second of two paired runs.** -/
theorem join_paired_right {base s0 t0 s1 : Formal.Cap.St} {h h' : Held} {key : Std.Usize}
    (r : Formal.Cap.Paired P D s0 t0 s1 (absI kd base h.tables h.ipc h.clock))
    (J : Joined P kd base h group key tid h') (hout : ¬ D group.val)
    (N : ∀ q, D q → Formal.Cap.Fresh (absI kd base h.tables h.ipc h.clock) q →
      Formal.Cap.Fresh (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock) q) :
    Formal.Cap.Paired P D s0 t0 s1 (absI kd (joinBase base tid.val) h'.tables h'.ipc h'.clock) :=
  Formal.Cap.Paired.right_as r (join_does J) hout N

/-- **The same join by a member of `D` extends two paired runs.** -/
theorem join_paired_both {b1 b2 s0 t0 : Formal.Cap.St} {h1 h1' h2 h2' : Held}
    {k1 k2 : Std.Usize}
    (r : Formal.Cap.Paired P D s0 t0 (absI kd b1 h1.tables h1.ipc h1.clock)
      (absI kd b2 h2.tables h2.ipc h2.clock))
    (J1 : Joined P kd b1 h1 group k1 tid h1') (J2 : Joined P kd b2 h2 group k2 tid h2')
    (hD : D group.val) :
    Formal.Cap.Paired P D s0 t0 (absI kd (joinBase b1 tid.val) h1'.tables h1'.ipc h1'.clock)
      (absI kd (joinBase b2 tid.val) h2'.tables h2'.ipc h2'.clock) :=
  Formal.Cap.Paired.both_as r (join_does J1) (join_does J2) hD
end

#print axioms join_paired_left
#print axioms join_paired_right
#print axioms join_paired_both

end NonosExtraction.CapCoreView
