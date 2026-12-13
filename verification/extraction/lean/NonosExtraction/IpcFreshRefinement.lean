/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**IPC steps in two paired runs, over the specification (F-7).** No IPC
step writes the table a thread acts on or a process: `fresh_send`,
`fresh_sendBlock`, `fresh_recv`, `fresh_recvBlock`, `fresh_reply`,
`fresh_signal` and `fresh_wait` keep every fresh process fresh.
`SendAs.paired_left`, `RecvAs.paired_left` and the right forms: a send or
a receive by a thread acting outside `D` extends one of two paired runs.
-/

import NonosExtraction.CapCoreIpcAsRefinement
import Formal.Cap.StepAsLife

namespace NonosExtraction.CapCoreView

open Formal.Cap

section
variable {P : Plat} {s s' : St} {q c h : Pid}

theorem fresh_send {r : Pid} {m : List Nat} {call : Bool} (d : StepAs P s s' (.send c h r m call))
    (f : Fresh s q) : Fresh s' q := by
  obtain ⟨st, e⟩ := d; cases e; exact f

theorem fresh_sendBlock {m : List Nat} {call : Bool} (d : StepAs P s s' (.sendBlock c h m call))
    (f : Fresh s q) : Fresh s' q := by
  obtain ⟨st, e⟩ := d; cases e; exact f

theorem fresh_recv {r : Pid} (d : StepAs P s s' (.recv c h r)) (f : Fresh s q) : Fresh s' q := by
  obtain ⟨st, e⟩ := d; cases e; exact f

theorem fresh_recvBlock (d : StepAs P s s' (.recvBlock c h)) (f : Fresh s q) : Fresh s' q := by
  obtain ⟨st, e⟩ := d; cases e; exact f

theorem fresh_reply {m : List Nat} (d : StepAs P s s' (.reply c m)) (f : Fresh s q) :
    Fresh s' q := by
  obtain ⟨st, e⟩ := d; cases e; exact f

theorem fresh_signal {b : Nat} (d : StepAs P s s' (.signal c h b)) (f : Fresh s q) :
    Fresh s' q := by
  obtain ⟨st, e⟩ := d; cases e; exact f

theorem fresh_wait (d : StepAs P s s' (.wait c h)) (f : Fresh s q) : Fresh s' q := by
  obtain ⟨st, e⟩ := d; cases e; exact f
end

section
variable {P : Plat} {D : Pid → Prop} {s0 t0 s1 t1 s2 t2 : St} {c h : Pid}

theorem SendAs.paired_left {m : List Nat} {call : Bool} (r : Paired P D s0 t0 s1 t1)
    (d : SendAs P s1 s2 c h m call) (hout : ¬ D (s1.ipc.space c)) : Paired P D s0 t0 s2 t1 := by
  rcases d with d | ⟨_, d⟩
  · exact Paired.left_as r d hout (fun _ _ f => fresh_sendBlock d f)
  · exact Paired.left_as r d hout (fun _ _ f => fresh_send d f)

theorem SendAs.paired_right {m : List Nat} {call : Bool} (r : Paired P D s0 t0 s1 t1)
    (d : SendAs P t1 t2 c h m call) (hout : ¬ D (t1.ipc.space c)) : Paired P D s0 t0 s1 t2 := by
  rcases d with d | ⟨_, d⟩
  · exact Paired.right_as r d hout (fun _ _ f => fresh_sendBlock d f)
  · exact Paired.right_as r d hout (fun _ _ f => fresh_send d f)

theorem RecvAs.paired_left (r : Paired P D s0 t0 s1 t1) (d : RecvAs P s1 s2 c h)
    (hout : ¬ D (s1.ipc.space c)) : Paired P D s0 t0 s2 t1 := by
  rcases d with d | ⟨_, d⟩
  · exact Paired.left_as r d hout (fun _ _ f => fresh_recvBlock d f)
  · exact Paired.left_as r d hout (fun _ _ f => fresh_recv d f)

theorem RecvAs.paired_right (r : Paired P D s0 t0 s1 t1) (d : RecvAs P t1 t2 c h)
    (hout : ¬ D (t1.ipc.space c)) : Paired P D s0 t0 s1 t2 := by
  rcases d with d | ⟨_, d⟩
  · exact Paired.right_as r d hout (fun _ _ f => fresh_recvBlock d f)
  · exact Paired.right_as r d hout (fun _ _ f => fresh_recv d f)
end

#print axioms fresh_send
#print axioms fresh_sendBlock
#print axioms fresh_recv
#print axioms fresh_recvBlock
#print axioms fresh_reply
#print axioms fresh_signal
#print axioms fresh_wait
#print axioms SendAs.paired_left
#print axioms SendAs.paired_right
#print axioms RecvAs.paired_left
#print axioms RecvAs.paired_right

end NonosExtraction.CapCoreView
