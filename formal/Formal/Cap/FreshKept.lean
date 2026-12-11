/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A free pid a step does not take is left as it was.** `Fresh s q`: no
process lives at `q` and no thread of a process has that pid. `fresh_rest`:
a step after which `q` still acts on no table keeps the inbox, the reply
right and the wait bits recorded at `q` (a process that exited leaves its
last inbox and wait bits behind). `dead_stays`: a pid with no process has
none after a step, unless the step takes it while it is free.
-/

import Formal.Cap.Space
import Formal.Cap.Ipc

namespace Formal.Cap

open St

theorem fresh_rest {P : Plat} {s s' : St} (J : IpcInv P s) (st : Step P s s') {q : Pid}
    (hf : Fresh s q) (hs : s'.ipc.space q = q) :
    s'.ipc.inbox q = s.ipc.inbox q ∧ s'.ipc.replyTo q = s.ipc.replyTo q ∧
      s'.ipc.got q = s.ipc.got q := by
  obtain ⟨hrun, hrep⟩ := J.dead q (by rw [hf.1]; exact hf.2)
  have live : ∀ {c : Pid} {h : Handle} {k : Cap}, s.lookup ⟨s.ipc.space c, h⟩ = some k → q ≠ c :=
    fun hk e => maskOf_of_lookup hk (by rw [← e, hf.1]; exact hf.2)
  cases st with
  | create | memCreate | copy | mint | transfer | spawn | signal | asMap | asUnmap | memSeal
    | setPrio | maskSet | sendBlock | recvBlock | move | delete => exact ⟨rfl, rfl, rfl⟩
  | revoke s2 c h k _ R => rw [R.ipc]; exact ⟨rfl, rfl, rfl⟩
  | exit p hp =>
    have : q ≠ p := fun e => hp (e ▸ hf.2)
    exact ⟨rfl, by simp [exitPost, setF_apply, this], rfl⟩
  | threadLeave u hu =>
    have : q ≠ u := fun e => hu (e ▸ hf.1)
    simp [threadLeavePost, setF_apply, this, hrep]
  | threadLeaveLeader u _ hu =>
    have : q ≠ u := fun e => hu (e ▸ hf.2)
    simp [threadLeavePost, setF_apply, this, hrep]
  | threadJoin c u ha =>
    have : q ≠ u := fun e => by
      subst e
      have : c = q := by simpa [threadJoinPost, setF_apply] using hs
      exact ha.1 (this ▸ hf.2)
    simp [threadJoinPost, setF_apply, this]
  | send c h k r hr m call _ _ _ _ hrecv =>
    have : q ≠ r := fun e => by rw [← e, hrun] at hrecv; cases hrecv
    cases call <;> simp [deliverPost, St.tick, setF_apply, this]
  | recv c h k q0 hq b m call _ hk =>
    have := live hk
    cases call <;> simp [takePost, St.tick, setF_apply, this]
  | reply c q0 m _ hr =>
    have h1 : q ≠ q0 := fun e => by
      have := J.replyBack c q0 hr; rw [← e, hrun] at this; cases this
    have h2 : q ≠ c := fun e => by rw [← e, hrep] at hr; cases hr
    simp [replyPost, St.tick, setF_apply, h1, h2]
  | wait c h k _ hk =>
    have := live hk
    simp [waitPost, St.tick, setF_apply, this]

theorem dead_stays {P : Plat} {s s' : St} (st : Step P s s') {q : Pid} (hq : s.maskOf q = none)
    (hn : Fresh s q → Fresh s' q) : s'.maskOf q = none := by
  cases st with
  | create c o kind r h => rw [maskOf_create]; exact hq
  | memCreate c o r h fs => exact (maskOf_create s c o .memoryObject r h q).trans hq
  | copy | mint | transfer => rw [maskOf_derive]; exact hq
  | move => rw [maskOf_move]; exact hq
  | delete => rw [maskOf_delete]; exact hq
  | revoke s2 c h k _ R => rw [R.mask]; exact hq
  | spawn c m child verified o r h _ _ hfr =>
    by_cases e : q = child
    · exact (hn (e ▸ hfr)).2
    · rw [maskOf_spawn, if_neg e]; exact hq
  | exit p => rw [maskOf_exit]; split
              · rfl
              · exact hq
  | maskSet p m => rw [maskOf_maskSetPost]; split
                   · rw [hq]; rfl
                   · exact hq
  | threadJoin | threadLeave | threadLeaveLeader | send | sendBlock | recv | recvBlock | reply
    | signal | wait | asMap | asUnmap | memSeal | setPrio => exact hq

end Formal.Cap
