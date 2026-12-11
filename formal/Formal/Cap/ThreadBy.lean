/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Locality of thread states with the actor named (proof target F2).

`thread_by`: a step taken by process `a` changes what thread `t` is doing
only when `a` is the process of `t`, or `a` holds a capability to an object
the process of `t` also holds, or `t` waits on a reply from a thread of `a`.
The end of `t`, and of the thread `t` waits on, are steps taken by the
process the ending thread acted for.
-/

import Formal.Cap.ThreadFrame
import Formal.Cap.TableBy

namespace Formal.Cap

open St

/-- A live process is the table its own first thread acts on. -/
theorem space_live {s : St} (K : SpaceInv s) {p : Pid} (hp : s.maskOf p ≠ none) :
    s.ipc.space p = p :=
  Classical.byContradiction fun h => hp (K p h).2

/-- What the end of thread `u` changes: `u`, and a thread waiting on it. -/
theorem end_changes {s : St} {u t : Pid} (hc : s.ipc.th t ≠
    (if t = u ∨ s.ipc.th t = TState.replyWait u then TState.running else s.ipc.th t)) :
    t = u ∨ s.ipc.th t = TState.replyWait u :=
  Classical.byContradiction fun h => hc (by rw [if_neg h])

theorem thread_by {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (K : SpaceInv s)
    {st : Step P s s'} {a : Pid} (hb : StepBy st a) {t : Pid} (hc : s.ipc.th t ≠ s'.ipc.th t) :
    a = s.ipc.space t ∨ Shares s a (s.ipc.space t) ∨
      ∃ u, s.ipc.th t = TState.replyWait u ∧ a = s.ipc.space u := by
  have hb0 := hb
  cases hb with
  | create | memCreate | copy | mint | transfer | spawn | signal | wait | asMap | asUnmap
    | memSeal | setPrio | maskSet => exact absurd rfl hc
  | move | delete =>
    exact (table_by I J hb0 (cancel_table J hc)).2.elim Or.inl (fun h => Or.inr (Or.inl h))
  | @revoke _ _ h0 k hk R hrun =>
    rw [R.ipc] at hc
    exact (table_by I J hb0 (cancel_table J hc)).2.elim Or.inl (fun h => Or.inr (Or.inl h))
  | @exit _ hp _ hth =>
    rcases end_changes hc with h | h
    · subst h; exact absurd (by simp [exitPost, hth.1]) hc
    · exact Or.inr (Or.inr ⟨a, h, (space_live K hp).symm⟩)
  | @threadLeave u _ =>
    rcases end_changes hc with h | h
    · subst h; exact Or.inl rfl
    · exact Or.inr (Or.inr ⟨u, h, rfl⟩)
  | @threadLeaveLeader u _ _ =>
    rcases end_changes hc with h | h
    · subst h; exact Or.inl rfl
    · exact Or.inr (Or.inr ⟨u, h, rfl⟩)
  | @threadJoin _ u _ hfr =>
    change s.ipc.th t ≠ setF s.ipc.th u TState.running t at hc
    rw [setF_apply] at hc
    by_cases h : t = u
    · subst h
      rw [if_pos rfl, (J.dead t (by rw [hfr.1]; exact hfr.2)).1] at hc
      exact absurd rfl hc
    · rw [if_neg h] at hc; exact absurd rfl hc
  | @send c h k r hr m call hrun hk _ _ hrecv =>
    change s.ipc.th t ≠ setF (setF s.ipc.th r TState.running) c _ t at hc
    rw [setF_apply, setF_apply] at hc
    by_cases h1 : t = c
    · subst h1; exact Or.inl rfl
    · by_cases h2 : t = r
      · subst h2
        obtain ⟨k', e1, e2, -⟩ := J.recvAuth t _ _ hrecv
        exact Or.inr (Or.inl ⟨k.obj, ⟨h, k, hk, rfl⟩, ⟨hr, k', e1, e2⟩⟩)
      · rw [if_neg h1, if_neg h2] at hc; exact absurd rfl hc
  | @recv c h k q hq b m call hrun hk _ _ _ hsend =>
    change s.ipc.th t ≠ setF s.ipc.th q _ t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = q
    · subst h1
      obtain ⟨k', e1, e2, -⟩ := J.sendAuth t _ _ _ _ _ hsend
      exact Or.inr (Or.inl ⟨k.obj, ⟨h, k, hk, rfl⟩, ⟨hq, k', e1, e2⟩⟩)
    · rw [if_neg h1] at hc; exact absurd rfl hc
  | @sendBlock c h k m call hrun hk =>
    change s.ipc.th t ≠ setF s.ipc.th c _ t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = c
    · subst h1; exact Or.inl rfl
    · rw [if_neg h1] at hc; exact absurd rfl hc
  | @recvBlock c h k hrun hk =>
    change s.ipc.th t ≠ setF s.ipc.th c _ t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = c
    · subst h1; exact Or.inl rfl
    · rw [if_neg h1] at hc; exact absurd rfl hc
  | @reply c q m hrun hrep =>
    change s.ipc.th t ≠ setF s.ipc.th q TState.running t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = q
    · subst h1; exact Or.inr (Or.inr ⟨c, J.replyBack c t hrep, rfl⟩)
    · rw [if_neg h1] at hc; exact absurd rfl hc

end Formal.Cap
