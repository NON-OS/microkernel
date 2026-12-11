/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The life steps with their labels.** `StepAs.threadJoin`,
`.threadLeave`, `.threadLeaveLeader`, `.exit` and `.maskSet` build
`StepAs` from the premises of the `Step` constructor of the same name, for
the refinements of thread join and leave, process close and the class mask
change. `Paired.left_as` and `Paired.right_as`: a labelled step by a process
outside `D` extends one of two paired runs.
-/

import Formal.Cap.StepAs

namespace Formal.Cap

theorem StepAs.threadJoin {P : Plat} (s : St) (c t : Pid) (a1 : Acts s c) (a2 : Fresh s t) :
    StepAs P s (threadJoinPost s c t) (.threadJoin c t) :=
  ⟨Step.threadJoin s c t a1 a2, Does.threadJoin (a1 := a1) (a2 := a2)⟩

theorem StepAs.threadLeave {P : Plat} (s : St) (t : Pid) (a1 : s.ipc.space t ≠ t) :
    StepAs P s (threadLeavePost s t) (.threadLeave t) :=
  ⟨Step.threadLeave s t a1, Does.threadLeave (a1 := a1)⟩

theorem StepAs.threadLeaveLeader {P : Plat} (s : St) (t : Pid) (a1 : s.ipc.space t = t)
    (a2 : s.maskOf t ≠ none) : StepAs P s (threadLeavePost s t) (.threadLeave t) :=
  ⟨Step.threadLeaveLeader s t a1 a2, Does.threadLeaveLeader (a1 := a1) (a2 := a2)⟩

theorem StepAs.exit {P : Plat} (s : St) (p : Pid) (a1 : s.maskOf p ≠ none)
    (a2 : ∀ h, s.lookup ⟨p, h⟩ = none)
    (a3 : s.ipc.th p = .running ∧ ∀ u, s.ipc.space u = p → u = p) :
    StepAs P s (exitPost s p) (.exit p) :=
  ⟨Step.exit s p a1 a2 a3, Does.exit (a1 := a1) (a2 := a2) (a3 := a3)⟩

theorem StepAs.maskSet {P : Plat} (s : St) (p : Pid) (m : Caps) (a1 : s.maskOf p ≠ none)
    (a2 : Within m P.ceiling)
    (a3 : ∀ h k, s.lookup ⟨p, h⟩ = some k → has m (P.classOf k.obj k.kind) = true) :
    StepAs P s (maskSetPost s p m) (.maskSet p m) :=
  ⟨Step.maskSet s p m a1 a2 a3, Does.maskSet (a1 := a1) (a2 := a2) (a3 := a3)⟩

/-- A labelled step outside `D` extends the first of two paired runs. -/
theorem Paired.left_as {P : Plat} {D : Pid → Prop} {s t s1 t1 s2 : St} {l : Act}
    (r : Paired P D s t s1 t1) (d : StepAs P s1 s2 l) (hout : ¬ D (l.actor s1))
    (N : ∀ q, D q → Fresh s1 q → Fresh s2 q) : Paired P D s t s2 t1 := by
  obtain ⟨st, e⟩ := d; exact Paired.left r (does_by e) hout N

/-- A labelled step outside `D` extends the second of two paired runs. -/
theorem Paired.right_as {P : Plat} {D : Pid → Prop} {s t s1 t1 t2 : St} {l : Act}
    (r : Paired P D s t s1 t1) (d : StepAs P t1 t2 l) (hout : ¬ D (l.actor t1))
    (N : ∀ q, D q → Fresh t1 q → Fresh t2 q) : Paired P D s t s1 t2 := by
  obtain ⟨st, e⟩ := d; exact Paired.right r (does_by e) hout N

end Formal.Cap
