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
the caller: the five table calls of the capability core build it through
`StepOf.copy`, `.mint`, `.move`, `.delete` and `.revoke`, each with the
premises of the `Step` constructor of the same name, and `StepOf.step`
drops the actor.
-/

import Formal.Cap.Actor

namespace Formal.Cap

open St

/-- Some specification step from `s` to `s'` is taken by the process `a`. -/
def StepOf (P : Plat) (s s' : St) (a : Pid) : Prop := ∃ st : Step P s s', StepBy st a

theorem StepOf.step {P : Plat} {s s' : St} {a : Pid} (h : StepOf P s s' a) : Step P s s' := by
  obtain ⟨st, _⟩ := h; exact st

theorem StepOf.copy {P : Plat} (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle)
    (r : Rights) (a1 : s.lookup ⟨c, hs⟩ = some k) (a2 : Within r k.rights)
    (a3 : Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind)) (a4 : Acts s c) :
    StepOf P s (derivePost s ⟨c, hs⟩ ⟨c, hd⟩ k r k.badge) c :=
  ⟨Step.copy s c hs k hd r a1 a2 a3 a4, StepBy.copy (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4)⟩

theorem StepOf.mint {P : Plat} (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle)
    (r : Rights) (b : Badge) (a1 : s.lookup ⟨c, hs⟩ = some k) (a2 : Within r k.rights)
    (a3 : k.kind = .endpoint ∨ k.kind = .notification) (a4 : k.badge = 0)
    (a5 : Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind)) (a6 : Acts s c) :
    StepOf P s (derivePost s ⟨c, hs⟩ ⟨c, hd⟩ k r b) c :=
  ⟨Step.mint s c hs k hd r b a1 a2 a3 a4 a5 a6,
    StepBy.mint (a1 := a1) (a2 := a2) (a3 := a3) (a4 := a4) (a5 := a5) (a6 := a6)⟩

theorem StepOf.move {P : Plat} (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle)
    (a1 : s.lookup ⟨c, hs⟩ = some k) (a2 : Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind))
    (a3 : Acts s c) : StepOf P s (movePost s ⟨c, hs⟩ ⟨c, hd⟩ k) c :=
  ⟨Step.move s c hs k hd a1 a2 a3, StepBy.move (a1 := a1) (a2 := a2) (a3 := a3)⟩

theorem StepOf.delete {P : Plat} (s : St) (c : Pid) (h : Handle) (k : Cap)
    (a1 : s.lookup ⟨c, h⟩ = some k) (a2 : Acts s c) :
    StepOf P s (deletePost s ⟨c, h⟩ k) c :=
  ⟨Step.delete s c h k a1 a2, StepBy.delete (a1 := a1) (a2 := a2)⟩

theorem StepOf.revoke {P : Plat} (s s' : St) (c : Pid) (h : Handle) (k : Cap)
    (a1 : s.lookup ⟨c, h⟩ = some k) (a2 : RevokePost s s' ⟨c, h⟩) (a3 : Acts s c) :
    StepOf P s s' c :=
  ⟨Step.revoke s s' c h k a1 a2 a3, StepBy.revoke (a1 := a1) (a2 := a2) (a3 := a3)⟩

end Formal.Cap
