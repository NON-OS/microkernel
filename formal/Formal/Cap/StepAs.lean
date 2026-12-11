/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A step with its label, as one proposition.** `StepAs P s s' l` says some
specification step from `s` to `s'` is the call `l` (`Does`). It is what a
refinement of the kernel code proves when it names the call: the five table
calls of the capability core build it through `StepAs.copy`, `.mint`,
`.move`, `.delete` and `.revoke`, each with the premises of the `Step`
constructor of the same name. `StepAs.of` gives the actor of the label
(`StepOf`), `StepAs.step` drops the label, and `Paired.both_as` pairs the
same call taken by a member in two runs.
-/

import Formal.Cap.StepOf
import Formal.Cap.Noninterference

namespace Formal.Cap

open St

/-- Some specification step from `s` to `s'` is the call `l`. -/
def StepAs (P : Plat) (s s' : St) (l : Act) : Prop := ∃ st : Step P s s', Does st l

theorem StepAs.of {P : Plat} {s s' : St} {l : Act} (h : StepAs P s s' l) :
    StepOf P s s' (l.actor s) := by
  obtain ⟨st, d⟩ := h; exact ⟨st, does_by d⟩

theorem StepAs.step {P : Plat} {s s' : St} {l : Act} (h : StepAs P s s' l) : Step P s s' :=
  h.of.step

theorem StepAs.copy {P : Plat} (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle)
    (r : Rights) (a1 : s.lookup ⟨c, hs⟩ = some k) (a2 : Within r k.rights)
    (a3 : Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind)) (a4 : Acts s c) :
    StepAs P s (derivePost s ⟨c, hs⟩ ⟨c, hd⟩ k r k.badge) (.copy c hs hd r) :=
  ⟨Step.copy s c hs k hd r a1 a2 a3 a4,
    Does.copy (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4)⟩

theorem StepAs.mint {P : Plat} (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle)
    (r : Rights) (b : Badge) (a1 : s.lookup ⟨c, hs⟩ = some k) (a2 : Within r k.rights)
    (a3 : k.kind = .endpoint ∨ k.kind = .notification) (a4 : k.badge = 0)
    (a5 : Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind)) (a6 : Acts s c) :
    StepAs P s (derivePost s ⟨c, hs⟩ ⟨c, hd⟩ k r b) (.mint c hs hd r b) :=
  ⟨Step.mint s c hs k hd r b a1 a2 a3 a4 a5 a6,
    Does.mint (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4) (a5 := a5) (a6 := a6)⟩

theorem StepAs.move {P : Plat} (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle)
    (a1 : s.lookup ⟨c, hs⟩ = some k) (a2 : Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind))
    (a3 : Acts s c) : StepAs P s (movePost s ⟨c, hs⟩ ⟨c, hd⟩ k) (.move c hs hd) :=
  ⟨Step.move s c hs k hd a1 a2 a3,
    Does.move (a1 := a1) (a2 := a2) (a3 := a3)⟩

theorem StepAs.delete {P : Plat} (s : St) (c : Pid) (h : Handle) (k : Cap)
    (a1 : s.lookup ⟨c, h⟩ = some k) (a2 : Acts s c) :
    StepAs P s (deletePost s ⟨c, h⟩ k) (.delete c h) :=
  ⟨Step.delete s c h k a1 a2,
    Does.delete (a1 := a1) (a2 := a2)⟩

theorem StepAs.revoke {P : Plat} (s s' : St) (c : Pid) (h : Handle) (k : Cap)
    (a1 : s.lookup ⟨c, h⟩ = some k) (a2 : RevokePost s s' ⟨c, h⟩) (a3 : Acts s c) :
    StepAs P s s' (.revoke c h) :=
  ⟨Step.revoke s s' c h k a1 a2 a3,
    Does.revoke (a1 := a1) (a2 := a2) (a3 := a3)⟩

/-- The same call by a member of `D`, taken in both of two paired runs. -/
theorem Paired.both_as {P : Plat} {D : Pid → Prop} {s t s1 t1 s2 t2 : St} {l : Act}
    (r : Paired P D s t s1 t1) (d1 : StepAs P s1 s2 l) (d2 : StepAs P t1 t2 l)
    (hD : D (l.actor s1)) : Paired P D s t s2 t2 := by
  obtain ⟨st1, e1⟩ := d1; obtain ⟨st2, e2⟩ := d2
  exact Paired.both r e1 e2 hD

end Formal.Cap
