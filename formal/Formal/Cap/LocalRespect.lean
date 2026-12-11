/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Local respect, the first unwinding condition of noninterference between
capsules (F-7): a step taken by a process that may not interfere with a set
of processes `D` (`Apart`) keeps everything of `D` (`Kept`).

`local_respect` puts together the locality theorems with the actor named:
`table_by`, `proc_by`, `thread_by`, `rest_by`, `obj_by` and `maps_by`.
-/

import Formal.Cap.Domain
import Formal.Cap.RestBy
import Formal.Cap.ProcBy
import Formal.Cap.ObjBy

namespace Formal.Cap

open St

/-- No cause `thread_by` or `rest_by` names holds of a thread of `D` when the
    actor is apart from `D`. -/
private theorem no_cause {P : Plat} {s : St} (J : IpcInv P s) {D : Pid → Prop} {a t : Pid}
    (A : Apart s D a) (ht : Of s D t)
    (h : a = s.ipc.space t ∨ Shares s a (s.ipc.space t) ∨
      (∃ u, s.ipc.th t = TState.replyWait u ∧ a = s.ipc.space u) ∨
      (∃ u, s.ipc.replyTo t = some u ∧ a = s.ipc.space u) ∨
      s.maskOf (s.ipc.space t) = none) : False := by
  rcases h with e | sh | ⟨u, hu, e⟩ | ⟨u, hu, e⟩ | hd
  · exact A.out (e ▸ ht.1)
  · exact A.obj _ ht.1 sh
  · exact (A.reply t u hu).1 ⟨ht.1, e.symm⟩
  · exact (A.reply u t (J.replyBack t u hu)).2 ⟨ht.1, e.symm⟩
  · exact ht.2 hd

/-- **Local respect.** A step taken by a process apart from `D` keeps
    everything of `D`. -/
theorem local_respect {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (K : SpaceInv s)
    {st : Step P s s'} {a : Pid} (hb : StepBy st a) {D : Pid → Prop} (A : Apart s D a) :
    Kept D s s' := by
  have proc : ∀ q, D q → s.maskOf q ≠ none → ¬ ProcChanged s s' q := fun q hq hl hc =>
    (proc_by hb hc).elim (fun e => A.out (e ▸ hq)) hl
  have rest : ∀ t, Of s D t → ¬ RestChanged s s' t := fun t ht hc =>
    no_cause J A ht (rest_by J K hb hc)
  have obj : ∀ o, Own s D o → ¬ ObjChanged s s' o := fun o ho hc =>
    A.out (ho.2 a (obj_by hb ho.1 hc))
  have nn : ∀ {α : Type} {x y : α}, ¬ x ≠ y → y = x :=
    fun h => Classical.byContradiction fun e => h (fun e' => e e'.symm)
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro q hq h
    apply Classical.byContradiction; intro hne
    rcases (table_by I J hb ⟨h, fun e => hne e.symm⟩).2 with e | sh
    · exact A.out (e ▸ hq)
    · exact A.obj q hq sh
  · exact fun q hq hl => nn fun h => proc q hq hl (Or.inl h)
  · exact fun q hq hl => nn fun h => proc q hq hl (Or.inr (Or.inl h))
  · exact fun q hq hl => nn fun h => proc q hq hl (Or.inr (Or.inr h))
  · intro t ht
    apply Classical.byContradiction; intro hne
    rcases thread_by I J K hb (fun e => hne e.symm) with e | sh | h
    · exact no_cause J A ht (Or.inl e)
    · exact no_cause J A ht (Or.inr (Or.inl sh))
    · exact no_cause J A ht (Or.inr (Or.inr (Or.inl h)))
  · exact fun t ht => nn fun h => rest t ht (Or.inl h)
  · exact fun t ht => nn fun h => rest t ht (Or.inr (Or.inl h))
  · exact fun t ht => nn fun h => rest t ht (Or.inr (Or.inr (Or.inl h)))
  · exact fun t ht => nn fun h => rest t ht (Or.inr (Or.inr (Or.inr h)))
  · exact fun o ho => nn fun h => obj o ho (Or.inl h)
  · exact fun o ho => nn fun h => obj o ho (Or.inr (Or.inl h))
  · exact fun o ho => nn fun h => obj o ho (Or.inr (Or.inr (Or.inl h)))
  · exact fun o ho => nn fun h => obj o ho (Or.inr (Or.inr (Or.inr h)))
  · intro o ho hm
    apply Classical.byContradiction; intro hc
    rcases maps_by hb (Ne.symm hc) with hh | ⟨mo, hh, H⟩
    · exact A.out (ho.2 a hh)
    · apply hc; funext va
      rcases H va with e1 | ⟨_, e, he, hmo, _⟩
      · exact e1
      · subst hmo; exact absurd ((hm va e he).2 a hh) A.out

end Formal.Cap
