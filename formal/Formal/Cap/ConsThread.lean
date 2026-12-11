/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency: threads, exit and the class mask.** A thread join, the
end of a thread, a process exit and a class mask change write values the
label fixes, at places the label fixes, so from two states `D` sees alike
they leave two states `D` sees alike. A thread woken because the thread it
waited on ended is woken in both: what it waited on is part of its record.
-/

import Formal.Cap.ConsIpc

namespace Formal.Cap

open St

variable {P : Plat} {D : Pid → Prop} {s t : St}

theorem cons_join (B : Both P D s t) (c t0 : Pid) :
    View D (threadJoinPost s c t0) (threadJoinPost t c t0) := by
  refine view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl (fun u hu => ?_) (fun u hu => ?_)
    B.view.notif
  · by_cases e : u = t0
    · subst e; simp [threadJoinPost, setF_apply]
    · have := B.view.space u (by simpa [threadJoinPost, setF_apply, e] using hu)
      simpa [threadJoinPost, setF_apply, e] using this
  · by_cases e : u = t0
    · subst e; simp [threadJoinPost, setF_apply]
    · have hu' : D (s.ipc.space u) := by simpa [threadJoinPost, setF_apply, e] using hu
      exact ⟨setF_view (B.view.th u hu'), setF_view (B.view.inbox u hu'),
        setF_view (B.view.replyTo u hu'), setF_view (B.view.got u hu')⟩

theorem cons_leave (B : Both P D s t) (t0 : Pid) :
    View D (threadLeavePost s t0) (threadLeavePost t t0) := by
  refine view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl (fun u hu => ?_) (fun u hu => ?_)
    B.view.notif
  · by_cases e : u = t0
    · subst e; simp [threadLeavePost, setF_apply]
    · have := B.view.space u (by simpa [threadLeavePost, setF_apply, e] using hu)
      simpa [threadLeavePost, setF_apply, e] using this
  · by_cases e : u = t0
    · subst e; simp [threadLeavePost, setF_apply]
    · have hu' : D (s.ipc.space u) := by simpa [threadLeavePost, setF_apply, e] using hu
      refine ⟨?_, setF_view (B.view.inbox u hu'), ?_, setF_view (B.view.got u hu')⟩
      · simp only [threadLeavePost]; rw [B.view.th u hu']
      · simp only [threadLeavePost]; rw [B.view.replyTo u hu']

theorem cons_exit (B : Both P D s t) (p : Pid) : View D (exitPost s p) (exitPost t p) := by
  have V := B.view
  have live : ∀ q, (exitPost s p).maskOf q ≠ none → q ≠ p ∧ s.maskOf q ≠ none := fun q h => by
    rw [maskOf_exit] at h; by_cases e : q = p
    · rw [if_pos e] at h; exact absurd rfl h
    · rw [if_neg e] at h; exact ⟨e, h⟩
  have hb : ∀ q o, Holds (exitPost s p) q o → Holds s q o := fun q o ⟨h, k, hk, e⟩ => by
    rw [lookup_exit] at hk; by_cases e2 : q = p
    · rw [if_pos e2] at hk; cases hk
    · rw [if_neg e2] at hk; exact ⟨h, k, hk, e⟩
  exact
    { mask := fun q hq => by rw [maskOf_exit, maskOf_exit, V.mask q hq]
      table := fun q hq h => by rw [lookup_exit, lookup_exit]; split
                                · rfl
                                · exact V.table q hq h
      maxLvl := fun q hq hl => V.maxLvl q hq (live q hl).2
      made := fun q hq hl => setF_view (V.made q hq (live q hl).2)
      space := V.space
      th := fun u hu => by simp only [exitPost]; rw [V.th u hu]
      inbox := V.inbox
      replyTo := fun u hu => setF_view (V.replyTo u hu)
      got := V.got
      notif := fun q o hq h => V.notif q o hq (hb q o h)
      lvl := fun q o hq h => V.lvl q o hq (hb q o h)
      sealed := fun q o hq h => V.sealed q o hq (hb q o h)
      frames := fun q o hq h => V.frames q o hq (hb q o h)
      maps := fun q o hq h => V.maps q o hq (hb q o h) }

theorem cons_maskSet (B : Both P D s t) (p : Pid) (m : Caps) :
    View D (maskSetPost s p m) (maskSetPost t p m) := by
  have V := B.view
  have live : ∀ q, (maskSetPost s p m).maskOf q ≠ none → s.maskOf q ≠ none := fun q h e => by
    rw [maskOf_maskSetPost, e] at h; split at h <;> exact h rfl
  have hb : ∀ q o, Holds (maskSetPost s p m) q o → Holds s q o := fun q o ⟨h, k, hk, e⟩ =>
    ⟨h, k, lookup_maskSetPost s p m _ ▸ hk, e⟩
  exact
    { mask := fun q hq => by rw [maskOf_maskSetPost, maskOf_maskSetPost, V.mask q hq]
      table := fun q hq h => by
        rw [lookup_maskSetPost, lookup_maskSetPost]; exact V.table q hq h
      maxLvl := fun q hq hl => V.maxLvl q hq (live q hl)
      made := fun q hq hl => V.made q hq (live q hl)
      space := V.space, th := V.th, inbox := V.inbox, replyTo := V.replyTo, got := V.got
      notif := fun q o hq h => V.notif q o hq (hb q o h)
      lvl := fun q o hq h => V.lvl q o hq (hb q o h)
      sealed := fun q o hq h => V.sealed q o hq (hb q o h)
      frames := fun q o hq h => V.frames q o hq (hb q o h)
      maps := fun q o hq h => V.maps q o hq (hb q o h) }

end Formal.Cap
