/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.


**A chain of Deletes by one process, each step labelled (F-6, F-7).**
`DelChain` (`CapCoreDelChainDefRefinement.lean`).
`fresh_delete` and `fresh_maskSet`: neither a Delete nor a mask change of
another process makes a fresh process stale. `Paired.left_chain`,
`Paired.right_chain`: such a chain by a process outside `D` extends one of
two paired runs.
-/

import NonosExtraction.CapCoreMaskSpecRefinement
import NonosExtraction.CapCoreDelChainDefRefinement
import Formal.Cap.StepAsLife


set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem fresh_delete {P : Formal.Cap.Plat} {s s' : Formal.Cap.St} {p q : Formal.Cap.Pid}
    {h : Formal.Cap.Handle} (d : Formal.Cap.StepAs P s s' (.delete p h))
    (f : Formal.Cap.Fresh s q) : Formal.Cap.Fresh s' q := by
  obtain ⟨st, e⟩ := d
  cases e
  exact ⟨f.1, by rw [Formal.Cap.maskOf_delete]; exact f.2⟩

theorem fresh_maskSet {P : Formal.Cap.Plat} {s s' : Formal.Cap.St} {p q : Formal.Cap.Pid}
    {m : Formal.Caps} (d : Formal.Cap.StepAs P s s' (.maskSet p m))
    (f : Formal.Cap.Fresh s q) : Formal.Cap.Fresh s' q := by
  obtain ⟨st, e⟩ := d
  cases e with
  | @maskSet _ _ a1 _ _ =>
    refine ⟨f.1, ?_⟩
    rw [Formal.Cap.maskOf_maskSetPost]
    by_cases hq : q = p
    · subst hq; exact absurd f.2 a1
    · simp [hq, f.2]

variable {D : Formal.Cap.Pid → Prop} {P : Formal.Cap.Plat} {p : Formal.Cap.Pid}

theorem Paired.left_chain {s t s1 t1 s2 : Formal.Cap.St} (r : Formal.Cap.Paired P D s t s1 t1)
    (c : DelChain P p s1 s2) (hout : ¬ D p) : Formal.Cap.Paired P D s t s2 t1 := by
  induction c with
  | refl => exact r
  | tail _ _ d ih => exact Formal.Cap.Paired.left_as ih d hout (fun _ _ f => fresh_delete d f)

theorem Paired.right_chain {s t s1 t1 t2 : Formal.Cap.St} (r : Formal.Cap.Paired P D s t s1 t1)
    (c : DelChain P p t1 t2) (hout : ¬ D p) : Formal.Cap.Paired P D s t s1 t2 := by
  induction c with
  | refl => exact r
  | tail _ _ d ih => exact Formal.Cap.Paired.right_as ih d hout (fun _ _ f => fresh_delete d f)

#print axioms fresh_delete
#print axioms fresh_maskSet
#print axioms Paired.left_chain
#print axioms Paired.right_chain

end NonosExtraction.CapCoreView
