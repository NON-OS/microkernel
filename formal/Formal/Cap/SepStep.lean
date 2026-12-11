/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`sep_step`: every step, by a member or by an outsider, keeps a set of
processes separated. A reply comes to be owed only by a call over an endpoint
both processes hold, and a thread that joins a process is owed none.
-/

import Formal.Cap.Sep
import Formal.Cap.ThreadFrame

namespace Formal.Cap

open St

/-- A thread a cancel leaves waiting on a reply waited on it before. -/
private theorem cancel_wait {s' : St} {I : Ipc} {t u : Pid}
    (h : (cancelGone s' I).th t = TState.replyWait u) : I.th t = TState.replyWait u := by
  unfold cancelGone at h
  simp only at h
  split at h
  · split at h
    · exact h
    · cases h
  · exact h

/-- **No reply comes to be owed across the boundary.** -/
theorem sep_reply {P : Plat} {s s' : St} (J : IpcInv P s) (st : Step P s s')
    {D : Pid → Prop} (S : Sep s D) {t u : Pid} (h : s'.ipc.th t = TState.replyWait u) :
    D (s'.ipc.space t) ↔ D (s'.ipc.space u) := by
  cases st with
  | create | memCreate | copy | mint | transfer | spawn | maskSet | asMap | asUnmap | memSeal
    | setPrio | signal | wait => exact S.reply t u h
  | move | delete => exact S.reply t u (cancel_wait h)
  | revoke _ c h0 k hk R hrun =>
    rw [R.ipc] at h ⊢
    exact S.reply t u (cancel_wait h)
  | exit p =>
    simp only [exitPost] at h
    split at h
    · cases h
    · exact S.reply t u h
  | threadLeave x | threadLeaveLeader x =>
    simp only [threadLeavePost] at h
    split at h
    · cases h
    · rename_i hn
      have h1 : t ≠ x := fun e => hn (Or.inl e)
      have h2 : u ≠ x := fun e => hn (Or.inr (e ▸ h))
      simp only [threadLeavePost, setF_apply, if_neg h1, if_neg h2]
      exact S.reply t u h
  | threadJoin c x _ hfr =>
    simp only [threadJoinPost, setF_apply] at h
    split at h
    · cases h
    · rename_i h1
      have h2 : u ≠ x := by
        intro e; subst e
        have h3 := (J.dead u (by rw [hfr.1]; exact hfr.2)).2
        rw [J.replyPair t u h] at h3; cases h3
      simp only [threadJoinPost, setF_apply, if_neg h1, if_neg h2]
      exact S.reply t u h
  | send c hd k r hr m call hrun hk _ _ hrecv =>
    simp only [deliverPost, St.tick, setF_apply] at h
    change D (s.ipc.space t) ↔ D (s.ipc.space u)
    split at h
    · rename_i e; subst e
      cases call
      · cases h
      · simp only [if_true, TState.replyWait.injEq] at h; subst h
        obtain ⟨k', e1, e2, -⟩ := J.recvAuth _ _ _ hrecv
        exact same_side S ⟨hd, k, hk, rfl⟩ ⟨hr, k', e1, e2⟩
    · split at h
      · cases h
      · exact S.reply t u h
  | recv c hd k q hq b m call hrun hk _ _ _ hsend =>
    simp only [takePost, St.tick, setF_apply] at h
    change D (s.ipc.space t) ↔ D (s.ipc.space u)
    split at h
    · rename_i e; subst e
      cases call
      · cases h
      · simp only [if_true, TState.replyWait.injEq] at h; subst h
        obtain ⟨k', e1, e2, -⟩ := J.sendAuth t _ _ _ _ _ hsend
        exact same_side S ⟨hq, k', e1, e2⟩ ⟨hd, k, hk, rfl⟩
    · exact S.reply t u h
  | sendBlock c hd k m call =>
    simp only [sendBlockPost, St.tick, setF_apply] at h
    split at h
    · cases h
    · exact S.reply t u h
  | recvBlock c hd k =>
    simp only [recvBlockPost, St.tick, setF_apply] at h
    split at h
    · cases h
    · exact S.reply t u h
  | reply c q m =>
    simp only [replyPost, St.tick, setF_apply] at h
    split at h
    · cases h
    · exact S.reply t u h

/-- **A separated set stays separated.** -/
theorem sep_step {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s) (st : Step P s s')
    {D : Pid → Prop} (S : Sep s D) : Sep s' D :=
  ⟨fun _ _ hc hq => sep_shares I J st S hc hq, fun _ _ h => sep_reply J st S h⟩

end Formal.Cap
