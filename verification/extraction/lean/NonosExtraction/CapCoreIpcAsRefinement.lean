/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The labels of the IPC calls (F-7).** A send is labelled `.send c h r m
call`, with `r` the receiver the kernel took from the queue, or
`.sendBlock c h m call` when none waits: `SendAs`. A receive is labelled
`.recv c h q`, with `q` the sender it took, or `.recvBlock c h`: `RecvAs`.
Reply, signal and wait have one label each and use `StepAs` directly.
-/

import Formal.Cap.StepAs

namespace NonosExtraction.CapCoreView

/-- A send step from `s` to `s'` by thread `c` through handle `h`. -/
def SendAs (P : Formal.Cap.Plat) (s s' : Formal.Cap.St) (c h : Nat) (m : List Nat)
    (call : Bool) : Prop :=
  Formal.Cap.StepAs P s s' (.sendBlock c h m call) ∨
    ∃ r, Formal.Cap.StepAs P s s' (.send c h r m call)

/-- A receive step from `s` to `s'` by thread `c` through handle `h`. -/
def RecvAs (P : Formal.Cap.Plat) (s s' : Formal.Cap.St) (c h : Nat) : Prop :=
  Formal.Cap.StepAs P s s' (.recvBlock c h) ∨ ∃ q, Formal.Cap.StepAs P s s' (.recv c h q)

theorem SendAs.step {P : Formal.Cap.Plat} {s s' : Formal.Cap.St} {c h : Nat} {m : List Nat}
    {call : Bool} (d : SendAs P s s' c h m call) : Formal.Cap.Step P s s' := by
  rcases d with d | ⟨_, d⟩
  · exact d.step
  · exact d.step

theorem RecvAs.step {P : Formal.Cap.Plat} {s s' : Formal.Cap.St} {c h : Nat}
    (d : RecvAs P s s' c h) : Formal.Cap.Step P s s' := by
  rcases d with d | ⟨_, d⟩
  · exact d.step
  · exact d.step

end NonosExtraction.CapCoreView
