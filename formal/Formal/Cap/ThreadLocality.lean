/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`thread_locality` and `isolated_threads`, over the helpers of
`Formal.Cap.ThreadFrame`.
-/

import Formal.Cap.ThreadFrame

namespace Formal.Cap

open St

/-- A thread whose state an end of `u` changed waited on `u`, or is `u`. -/
private theorem ended {s s' : St} {u t : Pid} (he : Ends s s' u)
    (hc : s.ipc.th t ≠
      (if t = u ∨ s.ipc.th t = TState.replyWait u then TState.running else s.ipc.th t)) :
    ThreadCause s s' t := by
  by_cases h1 : s.ipc.th t = TState.replyWait u
  · exact Or.inr (Or.inl ⟨u, h1, Or.inr he⟩)
  · by_cases h2 : t = u
    · subst h2; exact Or.inr (Or.inr he)
    · rw [if_neg (fun h => h.elim h2 h1)] at hc; exact absurd rfl hc

/-- **Locality of thread states.** A step changes what thread `t` is doing
    only for one of the causes of `ThreadCause`. -/
theorem thread_locality {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (st : Step P s s') {t : Pid} (hc : s.ipc.th t ≠ s'.ipc.th t) : ThreadCause s s' t := by
  have st0 := st
  cases st with
  | create | memCreate | copy | mint | transfer | spawn | signal | wait | asMap | asUnmap
    | memSeal | setPrio | maskSet => exact absurd rfl hc
  | move | delete => exact Or.inl (table_locality I J st0 (cancel_table J hc))
  | revoke _ c h0 k hk R hrun =>
    rw [R.ipc] at hc
    exact Or.inl (table_locality I J st0 (cancel_table J hc))
  | exit p hp _ hth =>
    by_cases h2 : t = p
    · subst h2; exact absurd (by simp [exitPost, hth.1]) hc
    · exact ended (Or.inl ⟨hp, rfl⟩) hc
  | threadLeave u _ => exact ended (Or.inr rfl) hc
  | threadLeaveLeader u _ _ => exact ended (Or.inr rfl) hc
  | threadJoin c u _ hfr =>
    change s.ipc.th t ≠ setF s.ipc.th u TState.running t at hc
    rw [setF_apply] at hc
    by_cases h : t = u
    · subst h
      rw [if_pos rfl, (J.dead t (by rw [hfr.1]; exact hfr.2)).1] at hc
      exact absurd rfl hc
    · rw [if_neg h] at hc; exact absurd rfl hc
  | send c h k r hr m call hrun hk _ _ hrecv =>
    change s.ipc.th t ≠ setF (setF s.ipc.th r TState.running) c _ t at hc
    rw [setF_apply, setF_apply] at hc
    refine Or.inl ⟨_, acts_of_lookup hrun hk, ?_⟩
    by_cases h1 : t = c
    · subst h1; exact Or.inl rfl
    · by_cases h2 : t = r
      · subst h2
        obtain ⟨k', e1, e2, -⟩ := J.recvAuth t _ _ hrecv
        exact Or.inr ⟨k.obj, ⟨h, k, hk, rfl⟩, ⟨hr, k', e1, e2⟩⟩
      · rw [if_neg h1, if_neg h2] at hc; exact absurd rfl hc
  | recv c h k q hq b m call hrun hk _ _ _ hsend =>
    change s.ipc.th t ≠ setF s.ipc.th q _ t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = q
    · subst h1
      obtain ⟨k', e1, e2, -⟩ := J.sendAuth t _ _ _ _ _ hsend
      exact Or.inl ⟨_, acts_of_lookup hrun hk, Or.inr ⟨k.obj, ⟨h, k, hk, rfl⟩, ⟨hq, k', e1, e2⟩⟩⟩
    · rw [if_neg h1] at hc; exact absurd rfl hc
  | sendBlock c h k m call hrun hk =>
    change s.ipc.th t ≠ setF s.ipc.th c _ t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = c
    · subst h1; exact Or.inl ⟨_, acts_of_lookup hrun hk, Or.inl rfl⟩
    · rw [if_neg h1] at hc; exact absurd rfl hc
  | recvBlock c h k hrun hk =>
    change s.ipc.th t ≠ setF s.ipc.th c _ t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = c
    · subst h1; exact Or.inl ⟨_, acts_of_lookup hrun hk, Or.inl rfl⟩
    · rw [if_neg h1] at hc; exact absurd rfl hc
  | reply c q m hrun hrep =>
    change s.ipc.th t ≠ setF s.ipc.th q TState.running t at hc
    rw [setF_apply] at hc
    by_cases h1 : t = q
    · subst h1
      exact Or.inr (Or.inl ⟨c, J.replyBack c t hrep, Or.inl (acts_of_reply J hrun hrep)⟩)
    · rw [if_neg h1] at hc; exact absurd rfl hc

/-- **Isolated threads.** If no process acting outside `D` shares an object
    with a member of `D`, no thread of `D` ends in the step, and thread `t` of
    `D` waits on a reply only from a thread of `D`, a step by an outsider
    leaves what `t` is doing. -/
theorem isolated_threads {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (st : Step P s s') (D : Pid → Prop)
    (hout : ∀ c, Acts s c → ¬ D c) (hiso : ∀ c q, Acts s c → D q → ¬ Shares s c q)
    (hend : ∀ u, Ends s s' u → ¬ D (s.ipc.space u))
    {t : Pid} (ht : D (s.ipc.space t))
    (hrep : ∀ u, s.ipc.th t = TState.replyWait u → D (s.ipc.space u)) :
    s'.ipc.th t = s.ipc.th t := by
  apply Classical.byContradiction; intro hne
  rcases thread_locality I J st (fun e => hne e.symm) with
    ⟨c, ha, e | sh⟩ | ⟨u, hu, ha | he⟩ | he
  · subst e; exact hout _ ha ht
  · exact hiso c _ ha ht sh
  · exact hout _ ha (hrep u hu)
  · exact hend u he (hrep u hu)
  · exact hend t he ht

end Formal.Cap
