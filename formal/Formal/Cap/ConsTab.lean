/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency, the frame of a table call.** `view_tab` reduces a call
that writes capability slots to four duties: the slots of members alike,
the object counts alike, the thread states alike, and the objects members
hold after it alike. `objs_kept` meets the last for a call that creates no
object: what a member holds after was held by a member before (`seen_back`).
`cancel_view`: the wake of threads blocked through an emptied slot is the
same in both states, since it reads only the slots of the table a thread
acts on.
-/

import Formal.Cap.Seen

namespace Formal.Cap

open St

theorem isSome_unborn {a b : Option Cap} (e : b.map Cap.unborn = a.map Cap.unborn) :
    b.isSome = a.isSome := by
  cases a <;> cases b <;> first | rfl | cases e

/-- What `D` sees of an object. -/
def ObjSame (s t : St) (o : ObjRef) : Prop :=
  t.ipc.notif o = s.ipc.notif o ∧ t.sched.lvl o = s.sched.lvl o ∧
    t.mem.sealed o = s.mem.sealed o ∧ t.mem.frames o = s.mem.frames o ∧
    t.mem.maps o = s.mem.maps o

theorem view_tab {D : Pid → Prop} {s t s' t' : St} (V : View D s t)
    (k1 : ∀ q, s'.maskOf q = s.maskOf q) (k2 : ∀ q, t'.maskOf q = t.maskOf q)
    (x1 : s'.sched.maxLvl = s.sched.maxLvl) (x2 : t'.sched.maxLvl = t.sched.maxLvl)
    (e1 : s'.ipc.space = s.ipc.space) (e2 : t'.ipc.space = t.ipc.space)
    (f1 : s'.ipc.inbox = s.ipc.inbox) (f2 : t'.ipc.inbox = t.ipc.inbox)
    (g1 : s'.ipc.replyTo = s.ipc.replyTo) (g2 : t'.ipc.replyTo = t.ipc.replyTo)
    (j1 : s'.ipc.got = s.ipc.got) (j2 : t'.ipc.got = t.ipc.got)
    (htab : ∀ q, D q → ∀ h, (t'.lookup ⟨q, h⟩).map Cap.unborn = (s'.lookup ⟨q, h⟩).map Cap.unborn)
    (hmade : ∀ q, D q → s.maskOf q ≠ none → t'.made q = s'.made q)
    (hth : ∀ u, D (s.ipc.space u) → t'.ipc.th u = s'.ipc.th u)
    (hobj : ∀ q o, D q → Holds s' q o → ObjSame s' t' o) : View D s' t' :=
  { mask := fun q hq => by rw [k1, k2]; exact V.mask q hq
    table := htab
    maxLvl := fun q hq hl => by rw [x1, x2]; exact V.maxLvl q hq (k1 q ▸ hl)
    made := fun q hq hl => hmade q hq (k1 q ▸ hl)
    space := by rw [e1, e2]; exact V.space
    th := fun u hu => hth u (e1 ▸ hu)
    inbox := by rw [e1, f1, f2]; exact V.inbox
    replyTo := by rw [e1, g1, g2]; exact V.replyTo
    got := by rw [e1, j1, j2]; exact V.got
    notif := fun q o hq h => (hobj q o hq h).1
    lvl := fun q o hq h => (hobj q o hq h).2.1
    sealed := fun q o hq h => (hobj q o hq h).2.2.1
    frames := fun q o hq h => (hobj q o hq h).2.2.2.1
    maps := fun q o hq h => (hobj q o hq h).2.2.2.2 }

/-- An object a member held before is alike in two states `D` sees alike. -/
theorem View.obj {D : Pid → Prop} {s t : St} (V : View D s t) {p : Pid} {o : ObjRef} (hp : D p)
    (h : Holds s p o) : ObjSame s t o :=
  ⟨V.notif p o hp h, V.lvl p o hp h, V.sealed p o hp h, V.frames p o hp h, V.maps p o hp h⟩

/-- After a call that creates no object and changes none, the objects
    members hold are alike. -/
theorem objs_kept {P : Plat} {D : Pid → Prop} {s t s' t' : St} (B : Both P D s t)
    (st : Step P s s') (hc : s'.created = s.created)
    (n1 : s'.ipc.notif = s.ipc.notif) (n2 : t'.ipc.notif = t.ipc.notif)
    (x1 : s'.sched.lvl = s.sched.lvl) (x2 : t'.sched.lvl = t.sched.lvl)
    (m1 : s'.mem = s.mem) (m2 : t'.mem = t.mem) :
    ∀ q o, D q → Holds s' q o → ObjSame s' t' o := fun q o hq h => by
  obtain ⟨p, hp, h0⟩ := seen_back B.is B.js B.ss st hc hq h
  unfold ObjSame; rw [n1, n2, x1, x2, m1, m2]; exact B.view.obj hp h0

/-- The wake after slots were emptied is the same for a thread of `D`. -/
theorem cancel_view {D : Pid → Prop} {s t s' t' : St} (V : View D s t)
    (htab : ∀ q, D q → ∀ h, (t'.lookup ⟨q, h⟩).map Cap.unborn = (s'.lookup ⟨q, h⟩).map Cap.unborn)
    {u : Pid} (hu : D (s.ipc.space u)) :
    (cancelGone t' t.ipc).th u = (cancelGone s' s.ipc).th u := by
  unfold cancelGone
  simp only
  rw [V.th u hu, V.space u (Or.inl hu)]
  cases (s.ipc.th u).slot with
  | none => rfl
  | some h => simp only; rw [isSome_unborn (htab _ hu h)]

end Formal.Cap
