/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A step with its actor, as one proposition.** `StepOf P s s' a` says some
specification step from `s` to `s'` is taken by the process `a`
(`StepBy`). It is what a refinement of the kernel code proves when it names
the caller. `StepOf.step` drops the actor; `StepAs` (StepAs.lean) is the
same with the whole label of the call.
-/

import Formal.Cap.Actor

namespace Formal.Cap

open St

/-- Some specification step from `s` to `s'` is taken by the process `a`. -/
def StepOf (P : Plat) (s s' : St) (a : Pid) : Prop := ∃ st : Step P s s', StepBy st a

theorem StepOf.step {P : Plat} {s s' : St} {a : Pid} (h : StepOf P s s' a) : Step P s s' := by
  obtain ⟨st, _⟩ := h; exact st

end Formal.Cap
