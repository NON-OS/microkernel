/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Integrity over objects and mappings with the actor named (proof target F2).

- `obj_by`: a step taken by process `a` that changes the notification word,
  thread level, memory frames or seal of an object that existed before it was
  taken while `a` held a capability to that object.
- `maps_by`: a step taken by `a` that changes the mappings of address space
  `o` was taken while `a` held a capability to `o`, or is a seal by `a` of a
  memory object it holds that only removed writable mappings of that object.
-/

import Formal.Cap.Integrity
import Formal.Cap.Actor

namespace Formal.Cap

open St

/-- If every object other than `t` is unchanged, a changed object is `t`. -/
theorem changed_at {s s' : St} {o : ObjRef} (hc : ObjChanged s s' o) (t : ObjRef)
    (H : ∀ o, o ≠ t → s'.ipc.notif o = s.ipc.notif o ∧ s'.sched.lvl o = s.sched.lvl o ∧
      s'.mem.sealed o = s.mem.sealed o ∧ s'.mem.frames o = s.mem.frames o) : o = t := by
  apply Classical.byContradiction; intro hne
  obtain ⟨h1, h2, h3, h4⟩ := H o hne
  rcases hc with h | h | h | h
  · exact h h1.symm
  · exact h h2.symm
  · exact h h3.symm
  · exact h h4.symm

theorem obj_same {s s' : St} (h1 : s'.ipc.notif = s.ipc.notif)
    (h2 : s'.sched.lvl = s.sched.lvl) (h3 : s'.mem.sealed = s.mem.sealed)
    (h4 : s'.mem.frames = s.mem.frames) {o : ObjRef} (hc : ObjChanged s s' o) : False :=
  absurd (changed_at hc (o + 1) (fun o _ => ⟨congrFun h1 o, congrFun h2 o, congrFun h3 o,
    congrFun h4 o⟩)) (Nat.ne_of_lt (Nat.lt_succ_self o))

theorem obj_by {P : Plat} {s s' : St} {st : Step P s s'} {a : Pid} (hb : StepBy st a) {o : ObjRef}
    (hold : s.created o ≠ none) (hc : ObjChanged s s' o) : Holds s a o := by
  cases hb with
  | @signal c h k bits hrun hk =>
    have := changed_at hc k.obj (fun o ho => ⟨by simp [signalPost, St.tick, setF_apply, ho], rfl,
      rfl, rfl⟩)
    exact ⟨h, k, hk, this.symm⟩
  | @wait c h k hrun hk =>
    have := changed_at hc k.obj (fun o ho => ⟨by simp [waitPost, St.tick, setF_apply, ho], rfl,
      rfl, rfl⟩)
    exact ⟨h, k, hk, this.symm⟩
  | @setPrio _ h k l hrun hk =>
    have := changed_at hc k.obj (fun o ho => ⟨rfl, by simp [setPrioPost, St.tick, setF_apply, ho],
      rfl, rfl⟩)
    exact ⟨h, k, hk, this.symm⟩
  | @memSeal _ hm km hrun hk =>
    have := changed_at hc km.obj (fun o ho => ⟨rfl, rfl,
      by simp [sealPost, St.tick, setF_apply, ho], rfl⟩)
    exact ⟨hm, km, hk, this.symm⟩
  | @memCreate _ o' r h fs ho =>
    have := changed_at hc o' (fun o hne => ⟨rfl, rfl, rfl,
      by simp [memCreatePost, setF_apply, hne]⟩)
    subst this; exact absurd ho hold
  | @revoke _ _ h k _ R =>
    exact (obj_same (by rw [R.ipc]; rfl) (by rw [R.sched]) (by rw [R.mem]) (by rw [R.mem])
      hc).elim
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | asMap | asUnmap | threadJoin | threadLeave | threadLeaveLeader
    | maskSet => exact (obj_same rfl rfl rfl rfl hc).elim

theorem maps_by {P : Plat} {s s' : St} {st : Step P s s'} {a : Pid} (hb : StepBy st a) {o : ObjRef}
    (hc : s.mem.maps o ≠ s'.mem.maps o) :
    Holds s a o ∨ ∃ mo, Holds s a mo ∧ ∀ va, s'.mem.maps o va = s.mem.maps o va ∨
      (s'.mem.maps o va = none ∧ ∃ e, s.mem.maps o va = some e ∧ e.mo = mo ∧ e.write = true) := by
  cases hb with
  | @asMap _ ha ka hm km va i f w hrun hk =>
    refine Or.inl ⟨ha, ka, hk, ?_⟩
    apply Classical.byContradiction; intro hne
    exact hc (by simp [asMapPost, St.tick, setF_apply, Ne.symm hne])
  | @asUnmap _ ha ka va hrun hk =>
    refine Or.inl ⟨ha, ka, hk, ?_⟩
    apply Classical.byContradiction; intro hne
    exact hc (by simp [asUnmapPost, St.tick, setF_apply, Ne.symm hne])
  | @memSeal _ hm km hrun hk =>
    refine Or.inr ⟨km.obj, ⟨hm, km, hk, rfl⟩, fun va => ?_⟩
    simp only [sealPost, St.tick]
    cases he : s.mem.maps o va with
    | none => exact Or.inl rfl
    | some e =>
      by_cases hw : e.mo = km.obj ∧ e.write = true
      · exact Or.inr ⟨by simp [hw], e, rfl, hw.1, hw.2⟩
      · exact Or.inl (by simp [hw])
  | @revoke _ _ h k _ R => exact (hc (by rw [R.mem])).elim
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | signal | wait | memCreate | setPrio | threadJoin | threadLeave
    | threadLeaveLeader | maskSet => exact (hc rfl).elim

end Formal.Cap
