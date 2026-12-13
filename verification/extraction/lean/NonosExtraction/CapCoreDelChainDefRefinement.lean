/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Chains of steps (F-6, F-7).** `Steps P s s'`: zero or more
specification steps. `DelChain P p s s'`: zero or more `Step.delete`s, each the call
`.delete p h` of process `p`. The Delete loops of `close` and of a mask
change are such chains; `DelChain.steps` forgets the labels.
`CapCoreDelChainRefinement.lean` proves what a chain keeps.
-/

import Formal.Cap.StepAs

namespace NonosExtraction.CapCoreView

/-- Zero or more specification steps. -/
inductive Steps (P : Formal.Cap.Plat) : Formal.Cap.St → Formal.Cap.St → Prop
  | refl (s : Formal.Cap.St) : Steps P s s
  | tail {a b c : Formal.Cap.St} : Steps P a b → Formal.Cap.Step P b c → Steps P a c

inductive DelChain (P : Formal.Cap.Plat) (p : Formal.Cap.Pid) :
    Formal.Cap.St → Formal.Cap.St → Prop
  | refl (s : Formal.Cap.St) : DelChain P p s s
  | tail {a b c : Formal.Cap.St} (h : Formal.Cap.Handle) : DelChain P p a b →
      Formal.Cap.StepAs P b c (.delete p h) →
      DelChain P p a c

theorem DelChain.steps {P : Formal.Cap.Plat} {p : Formal.Cap.Pid} {a b : Formal.Cap.St}
    (c : DelChain P p a b) : Steps P a b := by
  induction c with
  | refl => exact .refl _
  | tail _ _ d ih => exact .tail ih d.step

#print axioms DelChain.steps

end NonosExtraction.CapCoreView
