/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Locality of the rest of the IPC state of a thread, with the actor named: its
inbox, the reply right it holds, the bits its last wait took and the table
it acts on.

`rest_by`: a step taken by process `a` changes one of these for thread `t`
only when `a` is the process of `t`, or `a` holds a capability to an object
the process of `t` also holds (a delivery to a blocked receiver), or `t`
waits on a reply from a thread of `a` (the reply arrives), or `t` owes a
reply to a thread of `a` (that thread ends, and the debt with it), or `t`
acts on the table of no live process (it joins one).
-/

import Formal.Cap.ThreadBy

namespace Formal.Cap

open St

/-- The inbox, reply right, last wait or table of thread `t` differs. -/
def RestChanged (s s' : St) (t : Pid) : Prop :=
  s.ipc.inbox t ≠ s'.ipc.inbox t ∨ s.ipc.replyTo t ≠ s'.ipc.replyTo t ∨
    s.ipc.got t ≠ s'.ipc.got t ∨ s.ipc.space t ≠ s'.ipc.space t

theorem rest_same {s s' : St} (h1 : s'.ipc.inbox = s.ipc.inbox)
    (h2 : s'.ipc.replyTo = s.ipc.replyTo) (h3 : s'.ipc.got = s.ipc.got)
    (h4 : s'.ipc.space = s.ipc.space) {t : Pid} (hc : RestChanged s s' t) : False := by
  rcases hc with h | h | h | h
  · exact h (congrFun h1 t).symm
  · exact h (congrFun h2 t).symm
  · exact h (congrFun h3 t).symm
  · exact h (congrFun h4 t).symm

theorem rest_by {P : Plat} {s s' : St} (J : IpcInv P s) (K : SpaceInv s)
    {st : Step P s s'} {a : Pid} (hb : StepBy st a) {t : Pid} (hc : RestChanged s s' t) :
    a = s.ipc.space t ∨ Shares s a (s.ipc.space t) ∨
      (∃ u, s.ipc.th t = TState.replyWait u ∧ a = s.ipc.space u) ∨
      (∃ u, s.ipc.replyTo t = some u ∧ a = s.ipc.space u) ∨
      s.maskOf (s.ipc.space t) = none := by
  cases hb with
  | create | memCreate | copy | mint | transfer | spawn | signal | asMap | asUnmap | memSeal
    | setPrio | maskSet | sendBlock | recvBlock | move | delete =>
    exact (rest_same rfl rfl rfl rfl hc).elim
  | @revoke _ _ h0 k hk R hrun =>
    exact (rest_same (by rw [R.ipc]; rfl) (by rw [R.ipc]; rfl) (by rw [R.ipc]; rfl)
      (by rw [R.ipc]; rfl) hc).elim
  | @exit _ hp _ hth =>
    by_cases h : t = a
    · subst h; exact Or.inl (space_live K hp).symm
    · exfalso; rcases hc with h1 | h1 | h1 | h1 <;> simp [exitPost, setF_apply, h] at h1
  | @threadLeave u _ =>
    by_cases h : t = u
    · subst h; exact Or.inl rfl
    · by_cases h2 : s.ipc.replyTo t = some u
      · exact Or.inr (Or.inr (Or.inr (Or.inl ⟨u, h2, rfl⟩)))
      · exfalso
        rcases hc with h1 | h1 | h1 | h1 <;> simp [threadLeavePost, setF_apply, h, h2] at h1
  | @threadLeaveLeader u _ _ =>
    by_cases h : t = u
    · subst h; exact Or.inl rfl
    · by_cases h2 : s.ipc.replyTo t = some u
      · exact Or.inr (Or.inr (Or.inr (Or.inl ⟨u, h2, rfl⟩)))
      · exfalso
        rcases hc with h1 | h1 | h1 | h1 <;> simp [threadLeavePost, setF_apply, h, h2] at h1
  | @threadJoin _ u _ hfr =>
    by_cases h : t = u
    · subst h; exact Or.inr (Or.inr (Or.inr (Or.inr (by rw [hfr.1]; exact hfr.2))))
    · exfalso
      rcases hc with h1 | h1 | h1 | h1 <;> simp [threadJoinPost, setF_apply, h] at h1
  | @send c h k r hr m call hrun hk _ _ hrecv =>
    by_cases h2 : t = r
    · subst h2
      obtain ⟨k', e1, e2, -⟩ := J.recvAuth t _ _ hrecv
      exact Or.inr (Or.inl ⟨k.obj, ⟨h, k, hk, rfl⟩, ⟨hr, k', e1, e2⟩⟩)
    · exfalso
      rcases hc with h1 | h1 | h1 | h1 <;> cases call <;>
        simp [deliverPost, St.tick, setF_apply, h2] at h1
  | @recv c h k q hq b m call hrun hk _ _ _ hsend =>
    by_cases h2 : t = c
    · subst h2; exact Or.inl rfl
    · exfalso
      rcases hc with h1 | h1 | h1 | h1 <;> cases call <;>
        simp [takePost, St.tick, setF_apply, h2] at h1
  | @reply c q m hrun hrep =>
    by_cases h2 : t = c
    · subst h2; exact Or.inl rfl
    · by_cases h3 : t = q
      · subst h3; exact Or.inr (Or.inr (Or.inl ⟨c, J.replyBack c t hrep, rfl⟩))
      · exfalso
        rcases hc with h1 | h1 | h1 | h1 <;> simp [replyPost, St.tick, setF_apply, h2, h3] at h1
  | @wait c h k hrun hk =>
    by_cases h2 : t = c
    · subst h2; exact Or.inl rfl
    · exfalso
      rcases hc with h1 | h1 | h1 | h1 <;> simp [waitPost, St.tick, setF_apply, h2] at h1

end Formal.Cap
