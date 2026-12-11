/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A step outside `D` keeps what `D` sees.** `view_out`: with `D` separated,
a step taken by a process outside `D` that takes no free pid of `D` leaves
the state the same to `D` (`View`). It is `local_respect` in the form the
unwinding needs, with what `Kept` leaves out: a member with no process stays
so (`dead_stays`), a free pid of `D` keeps its record (`fresh_rest`), and no
thread comes to act on the table of a member (`space_back`).
-/

import Formal.Cap.View
import Formal.Cap.FreshKept
import Formal.Cap.OutRun

namespace Formal.Cap

open St

/-- An object a member of a separated set holds is an object of the set. -/
theorem own_of_held {P : Plat} {s : St} (I : Inv P s) {D : Pid → Prop} (S : Sep s D) {q : Pid}
    {o : ObjRef} (hq : D q) (h : Holds s q o) : Own s D o := by
  refine ⟨?_, fun p hp => (same_side S hp h).2 hq⟩
  obtain ⟨hh, k, hk, ho⟩ := h
  obtain ⟨r, hr, _⟩ := I.origin _ k hk
  rw [← ho, hr]; exact Option.some_ne_none _

/-- A step outside `D` moves no thread onto the table of a member. -/
theorem space_back {P : Plat} {s s' : St} {st : Step P s s'} {a : Pid} (hb : StepBy st a)
    {D : Pid → Prop} (ha : ¬ D a) (O : Owned s D) {u : Pid} (h : D (s'.ipc.space u)) :
    D (s.ipc.space u) := by
  cases hb with
  | @threadJoin _ t _ _ =>
    by_cases e : u = t
    · subst e; simp [threadJoinPost, setF_apply] at h; exact absurd h ha
    · simpa [threadJoinPost, setF_apply, e] using h
  | @threadLeave t _ =>
    by_cases e : u = t
    · subst e; exact O u (by simpa [threadLeavePost, setF_apply] using h)
    · simpa [threadLeavePost, setF_apply, e] using h
  | @threadLeaveLeader t _ _ =>
    by_cases e : u = t
    · subst e; exact O u (by simpa [threadLeavePost, setF_apply] using h)
    · simpa [threadLeavePost, setF_apply, e] using h
  | @revoke _ _ _ _ _ R _ => rw [R.ipc] at h; exact h
  | _ => exact h

theorem view_out {P : Plat} {D : Pid → Prop} {s t t' : St} (V : View D s t) (I : Inv P t)
    (J : IpcInv P t) (K : SpaceInv t) {st : Step P t t'} {a : Pid} (hb : StepBy st a)
    (ha : ¬ D a) (S : Sep t D) (M : MapSep t D) (O : Owned t D)
    (N : ∀ q, D q → Fresh t q → Fresh t' q) : View D s t' := by
  have KP := local_respect I J K hb (apart_of_sep S ha)
  have J' := ipcinv_step I J st
  have fr : ∀ u, D (t.ipc.space u) → t.maskOf (t.ipc.space u) = none → Fresh t u ∧ Fresh t' u :=
    fun u hu hl => by
      have e : t.ipc.space u = u := Classical.byContradiction fun n => (K u n).1 hl
      have hF : Fresh t u := ⟨e, e ▸ hl⟩
      exact ⟨hF, N u (e ▸ hu) hF⟩
  have sp : ∀ u, D (t.ipc.space u) → t'.ipc.space u = t.ipc.space u := fun u hu => by
    by_cases hl : t.maskOf (t.ipc.space u) = none
    · obtain ⟨hF, hF'⟩ := fr u hu hl; rw [hF.1, hF'.1]
    · exact KP.space u ⟨hu, hl⟩
  have keep : ∀ u, D (t.ipc.space u) → t'.ipc.th u = t.ipc.th u ∧
      t'.ipc.inbox u = t.ipc.inbox u ∧ t'.ipc.replyTo u = t.ipc.replyTo u ∧
      t'.ipc.got u = t.ipc.got u := fun u hu => by
    by_cases hl : t.maskOf (t.ipc.space u) = none
    · obtain ⟨hF, hF'⟩ := fr u hu hl
      obtain ⟨r1, r2, r3⟩ := fresh_rest J st hF hF'.1
      refine ⟨?_, r1, r2, r3⟩
      rw [(J'.dead u (by rw [hF'.1]; exact hF'.2)).1, (J.dead u hl).1]
    · exact ⟨KP.th u ⟨hu, hl⟩, KP.inbox u ⟨hu, hl⟩, KP.replyTo u ⟨hu, hl⟩, KP.got u ⟨hu, hl⟩⟩
  have ts : ∀ u, D (s.ipc.space u) → D (t.ipc.space u) := fun u hu => by
    rw [V.space u (Or.inl hu)]; exact hu
  have own : ∀ q o, D q → Holds s q o → Own t D o := fun q o hq h =>
    own_of_held I S hq (view_holds V hq h)
  have live : ∀ q, D q → s.maskOf q ≠ none → t.maskOf q ≠ none := fun q hq hl => by
    rw [V.mask q hq]; exact hl
  exact
    { mask := fun q hq => by
        by_cases hl : t.maskOf q = none
        · rw [dead_stays st hl (N q hq), ← V.mask q hq, hl]
        · rw [KP.mask q hq hl]; exact V.mask q hq
      table := fun q hq h => by rw [KP.table q hq h]; exact V.table q hq h
      maxLvl := fun q hq hl => by rw [KP.maxLvl q hq (live q hq hl)]; exact V.maxLvl q hq hl
      made := fun q hq hl => by rw [KP.made q hq (live q hq hl)]; exact V.made q hq hl
      space := fun u hu => by
        have hu' : D (t.ipc.space u) := hu.elim (ts u) (fun h => space_back hb ha O h)
        rw [sp u hu']; exact V.space u (Or.inr hu')
      th := fun u hu => by rw [(keep u (ts u hu)).1]; exact V.th u hu
      inbox := fun u hu => by rw [(keep u (ts u hu)).2.1]; exact V.inbox u hu
      replyTo := fun u hu => by rw [(keep u (ts u hu)).2.2.1]; exact V.replyTo u hu
      got := fun u hu => by rw [(keep u (ts u hu)).2.2.2]; exact V.got u hu
      notif := fun q o hq h => by rw [KP.notif o (own q o hq h)]; exact V.notif q o hq h
      lvl := fun q o hq h => by rw [KP.lvl o (own q o hq h)]; exact V.lvl q o hq h
      sealed := fun q o hq h => by rw [KP.sealed o (own q o hq h)]; exact V.sealed q o hq h
      frames := fun q o hq h => by rw [KP.frames o (own q o hq h)]; exact V.frames q o hq h
      maps := fun q o hq h => by
        rw [KP.maps o (own q o hq h) (M q o hq (view_holds V hq h))]; exact V.maps q o hq h }

end Formal.Cap
