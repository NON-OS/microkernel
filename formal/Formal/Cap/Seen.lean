/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Two states a separated set sees alike, with their invariants.** `Both`
bundles `View D s t` with the invariants and the separation of each state:
the premises of step consistency. What a member reads is then the same in
both: the capability behind a handle up to `born` (`Both.cap`), the record
of a thread acting on the table of a member (`Both.thread`). `seen_back`
and `seen_new`: an object a member holds after a step was held by a member
before it, or is the object the step created.
-/

import Formal.Cap.ViewOut
import Formal.Cap.Blank

namespace Formal.Cap

open St

structure Both (P : Plat) (D : Pid → Prop) (s t : St) : Prop where
  view : View D s t
  is : Inv P s
  js : IpcInv P s
  ks : SpaceInv s
  bs : Blank s
  ms : MemInv s
  ss : Sep s D
  it : Inv P t
  jt : IpcInv P t
  kt : SpaceInv t
  bt : Blank t
  mt : MemInv t
  st : Sep t D

theorem Both.symm {P : Plat} {D : Pid → Prop} {s t : St} (B : Both P D s t) : Both P D t s :=
  ⟨view_symm B.view, B.it, B.jt, B.kt, B.bt, B.mt, B.st, B.is, B.js, B.ks, B.bs, B.ms, B.ss⟩

/-- The capability behind a handle of a member, in the other state. -/
theorem Both.cap {P : Plat} {D : Pid → Prop} {s t : St} (B : Both P D s t) {q : Pid} (hq : D q)
    {h : Handle} {k k' : Cap} (hk : s.lookup ⟨q, h⟩ = some k) (hk' : t.lookup ⟨q, h⟩ = some k') :
    k'.obj = k.obj ∧ k'.kind = k.kind ∧ k'.rights = k.rights ∧ k'.badge = k.badge ∧
      k'.parent = k.parent := by
  obtain ⟨k2, e2, e⟩ := unborn_some (B.view.table q hq h) hk
  rw [hk'] at e2; cases e2
  exact unborn_obj e

/-- The record of a thread that acts on the table of a member. -/
theorem Both.thread {P : Plat} {D : Pid → Prop} {s t : St} (B : Both P D s t) {u : Pid}
    (hu : D (s.ipc.space u)) : t.ipc.space u = s.ipc.space u ∧ t.ipc.th u = s.ipc.th u ∧
      t.ipc.inbox u = s.ipc.inbox u ∧ t.ipc.replyTo u = s.ipc.replyTo u ∧
      t.ipc.got u = s.ipc.got u :=
  ⟨B.view.space u (Or.inl hu), B.view.th u hu, B.view.inbox u hu, B.view.replyTo u hu,
    B.view.got u hu⟩

/-- An object a member holds after a step that creates none was held by a
    member before it. -/
theorem seen_back {P : Plat} {D : Pid → Prop} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (S : Sep s D) (st : Step P s s') (hc : s'.created = s.created) {q : Pid} {o : ObjRef}
    (hq : D q) (h : Holds s' q o) : ∃ p, D p ∧ Holds s p o := by
  have hold : s.created o ≠ none := by
    obtain ⟨hh, k, hk, ho⟩ := h
    obtain ⟨r, hr, _⟩ := (inv_step I st).origin _ k hk
    rw [← hc, ← ho, hr]; exact Option.some_ne_none _
  obtain ⟨p, hp, e⟩ := holder_side J st S hold h
  exact ⟨p, e.2 hq, hp⟩

/-- After a step that creates `o'`, an object a member holds is `o'` or was
    held by a member before. -/
theorem seen_new {P : Plat} {D : Pid → Prop} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (S : Sep s D) (st : Step P s s') {o' : ObjRef} {v : Option (Kind × Rights)}
    (hc : s'.created = setF s.created o' v) {q : Pid} {o : ObjRef} (hq : D q)
    (h : Holds s' q o) : o = o' ∨ ∃ p, D p ∧ Holds s p o := by
  by_cases e : o = o'
  · exact Or.inl e
  · have hold : s.created o ≠ none := by
      obtain ⟨hh, k, hk, ho⟩ := h
      obtain ⟨r, hr, _⟩ := (inv_step I st).origin _ k hk
      have : s'.created o = s.created o := by rw [hc, setF_apply, if_neg e]
      rw [← this, ← ho, hr]; exact Option.some_ne_none _
    obtain ⟨p, hp, e2⟩ := holder_side J st S hold h
    exact Or.inr ⟨p, e2.2 hq, hp⟩

end Formal.Cap
