/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A separated set of processes (F-7): no process outside `D` may interfere
with it under the policy of `Formal.Cap.Domain`.

`Sep s D`: no outsider holds a capability to an object a member holds, and
no reply is owed across the boundary of `D`. Every outsider is then apart
from `D` (`apart_of_sep`).

`sep_shares`: a step, by anyone, leaves no object held on both sides. A
capability crosses to another process only over an endpoint both hold, and an
object a step makes has one holder.
-/

import Formal.Cap.Domain
import Formal.Cap.Label

namespace Formal.Cap

open St

/-- No process outside `D` may interfere with `D`. -/
structure Sep (s : St) (D : Pid → Prop) : Prop where
  obj : ∀ c q, ¬ D c → D q → ¬ Shares s c q
  reply : ∀ t u, s.ipc.th t = TState.replyWait u → (D (s.ipc.space t) ↔ D (s.ipc.space u))

theorem apart_of_sep {s : St} {D : Pid → Prop} (S : Sep s D) {a : Pid} (ha : ¬ D a) :
    Apart s D a :=
  ⟨ha, fun q hq => S.obj a q ha hq, fun t u h =>
    ⟨fun ⟨h1, h2⟩ => ha (h2 ▸ (S.reply t u h).1 h1),
      fun ⟨h1, h2⟩ => ha (h2 ▸ (S.reply t u h).2 h1)⟩⟩

/-- Two holders of one object are on the same side of a separated set. -/
theorem same_side {s : St} {D : Pid → Prop} (S : Sep s D) {p q : Pid} {o : ObjRef}
    (hp : Holds s p o) (hq : Holds s q o) : D p ↔ D q :=
  ⟨fun h => Classical.byContradiction fun n => S.obj q p n h ⟨o, hq, hp⟩,
    fun h => Classical.byContradiction fun n => S.obj p q n h ⟨o, hp, hq⟩⟩

/-- A holder after a step of an object that existed is on the side of a
    process that held the object before it. -/
theorem holder_side {P : Plat} {s s' : St} (J : IpcInv P s) (st : Step P s s')
    {D : Pid → Prop} (S : Sep s D) {p : Pid} {o : ObjRef} (hold : s.created o ≠ none)
    (h : Holds s' p o) : ∃ p0, Holds s p0 o ∧ (D p0 ↔ D p) := by
  obtain ⟨hh, k, hk, ho⟩ := h
  subst ho
  rcases holds_origin J st (x := ⟨p, hh⟩) hk hold with h0 | ⟨c, e, h1, h2, h3⟩
  · exact ⟨p, h0, Iff.rfl⟩
  · exact ⟨c, h3, same_side S h1 h2⟩

/-- **No object comes to be held on both sides.** -/
theorem sep_shares {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (st : Step P s s')
    {D : Pid → Prop} (S : Sep s D) {c q : Pid} (hc : ¬ D c) (hq : D q) : ¬ Shares s' c q := by
  intro ⟨o, h1, h2⟩
  by_cases hf : s.created o = none
  · exact hc (fresh_one_holder I st hf h1 h2 ▸ hq)
  · obtain ⟨c0, a1, a2⟩ := holder_side J st S hf h1
    obtain ⟨q0, b1, b2⟩ := holder_side J st S hf h2
    exact hc (a2.1 ((same_side S a1 b1).2 (b2.2 hq)))

end Formal.Cap
