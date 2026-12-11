/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**An object the kernel has not created is blank.** `Blank s`: an object with
no creation record has no pending notification bit, the level 0, no seal and
no mapping. It holds at boot and every step keeps it (`blank_step`): a step
changes an object only through a capability to it, and a capability names a
created object (`Inv.origin`). With `MemInv.uncreated` (no frames) this makes
a newly created object the same object in any two runs.
-/

import Formal.Cap.Mem

namespace Formal.Cap

open St

def Blank (s : St) : Prop :=
  ∀ o, s.created o = none → s.ipc.notif o = 0 ∧ s.sched.lvl o = 0 ∧ s.mem.sealed o = false ∧
    s.mem.maps o = fun _ => none

theorem blank_init (P : Plat) : Blank (init P) := fun _ _ => ⟨rfl, rfl, rfl, rfl⟩

/-- A capability names a created object, so an uncreated one is another. -/
theorem ne_of_held {P : Plat} {s : St} (I : Inv P s) {x : Slot} {k : Cap}
    (hk : s.lookup x = some k) {o : ObjRef} (ho : s.created o = none) : o ≠ k.obj := by
  intro e
  obtain ⟨r, hr, _⟩ := I.origin x k hk
  rw [← e, ho] at hr; cases hr

theorem blank_step {P : Plat} {s s' : St} (I : Inv P s) (B : Blank s) (st : Step P s s') :
    Blank s' := by
  intro o ho'
  have ho := created_none_back st o ho'
  obtain ⟨b1, b2, b3, b4⟩ := B o ho
  cases st with
  | signal c h k bits _ hk =>
    have := ne_of_held I hk ho
    exact ⟨by simp [signalPost, St.tick, setF_apply, this, b1], b2, b3, b4⟩
  | wait c h k _ hk =>
    have := ne_of_held I hk ho
    exact ⟨by simp [waitPost, St.tick, setF_apply, this, b1], b2, b3, b4⟩
  | setPrio c h k l _ hk =>
    have := ne_of_held I hk ho
    exact ⟨b1, by simp [setPrioPost, St.tick, setF_apply, this, b2], b3, b4⟩
  | asMap c ha ka hm km va i f w _ hk =>
    have := ne_of_held I hk ho
    exact ⟨b1, b2, b3, by simp [asMapPost, St.tick, setF_apply, this, b4]⟩
  | asUnmap c ha ka va _ hk =>
    have := ne_of_held I hk ho
    exact ⟨b1, b2, b3, by simp [asUnmapPost, St.tick, setF_apply, this, b4]⟩
  | memSeal c hm km _ hk =>
    have := ne_of_held I hk ho
    refine ⟨b1, b2, by simp [sealPost, St.tick, setF_apply, this, b3], ?_⟩
    funext va
    simp [sealPost, St.tick, b4]
  | revoke s2 c h k _ R =>
    refine ⟨?_, by rw [R.sched]; exact b2, by rw [R.mem]; exact b3, by rw [R.mem]; exact b4⟩
    rw [R.ipc]; exact b1
  | create | memCreate | spawn | copy | mint | transfer | move | delete | exit | send
    | sendBlock | recv | recvBlock | reply | threadJoin | threadLeave | threadLeaveLeader
    | maskSet => exact ⟨b1, b2, b3, b4⟩

theorem blank_reachable {P : Plat} {s : St} (h : Reachable P s) : Blank s := by
  induction h with
  | boot => exact blank_init P
  | step hr st ih => exact blank_step (inv_reachable hr) ih st

end Formal.Cap
