/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The part of the state that belongs to a set of processes `D`, and the policy
that says which process may change it (F-7).

The policy. Process `a` may interfere with `D` when it is a member, when it
holds a capability to an object a member also holds (an endpoint, a
notification, a memory object: every channel of the specification goes
through one), or when a reply is owed between one of its threads and a thread
of a member. `Apart s D a` says none of these holds.

`Kept D s s'`: everything of `D` in `s` is the same in `s'`.
- Every slot of every member.
- For a live member: its class mask, scheduling maximum and object count.
- For a thread of a live member: what it is doing, its inbox, the reply
  right it holds, the bits its last wait took and the table it acts on.
- For an object of `D` (`Own`: it exists and only members hold it): its
  notification word, thread level, memory frames and seal.
- The mappings of an address space of `D` that maps only memory objects of
  `D`.

The ghost clock and the derivation times of capabilities are global and are
no part of this.
-/

import Formal.Cap.Isolation
import Formal.Cap.TableFrame

namespace Formal.Cap

open St

/-- Process `a` may not interfere with `D`. -/
structure Apart (s : St) (D : Pid → Prop) (a : Pid) : Prop where
  out : ¬ D a
  obj : ∀ q, D q → ¬ Shares s a q
  reply : ∀ t u, s.ipc.th t = TState.replyWait u →
    ¬ (D (s.ipc.space t) ∧ s.ipc.space u = a) ∧ ¬ (D (s.ipc.space u) ∧ s.ipc.space t = a)

/-- An object of `D`: it exists and only members of `D` hold it. -/
def Own (s : St) (D : Pid → Prop) (o : ObjRef) : Prop :=
  s.created o ≠ none ∧ PrivateTo s D o

/-- Thread `t` acts on the table of a live member of `D`. -/
def Of (s : St) (D : Pid → Prop) (t : Pid) : Prop :=
  D (s.ipc.space t) ∧ s.maskOf (s.ipc.space t) ≠ none

/-- Everything of `D` in `s` is the same in `s'`. -/
structure Kept (D : Pid → Prop) (s s' : St) : Prop where
  table : ∀ q, D q → ∀ h, s'.lookup ⟨q, h⟩ = s.lookup ⟨q, h⟩
  mask : ∀ q, D q → s.maskOf q ≠ none → s'.maskOf q = s.maskOf q
  maxLvl : ∀ q, D q → s.maskOf q ≠ none → s'.sched.maxLvl q = s.sched.maxLvl q
  made : ∀ q, D q → s.maskOf q ≠ none → s'.made q = s.made q
  th : ∀ t, Of s D t → s'.ipc.th t = s.ipc.th t
  inbox : ∀ t, Of s D t → s'.ipc.inbox t = s.ipc.inbox t
  replyTo : ∀ t, Of s D t → s'.ipc.replyTo t = s.ipc.replyTo t
  got : ∀ t, Of s D t → s'.ipc.got t = s.ipc.got t
  space : ∀ t, Of s D t → s'.ipc.space t = s.ipc.space t
  notif : ∀ o, Own s D o → s'.ipc.notif o = s.ipc.notif o
  lvl : ∀ o, Own s D o → s'.sched.lvl o = s.sched.lvl o
  sealed : ∀ o, Own s D o → s'.mem.sealed o = s.mem.sealed o
  frames : ∀ o, Own s D o → s'.mem.frames o = s.mem.frames o
  maps : ∀ o, Own s D o → (∀ va e, s.mem.maps o va = some e → Own s D e.mo) →
    s'.mem.maps o = s.mem.maps o

theorem kept_refl (D : Pid → Prop) (s : St) : Kept D s s :=
  ⟨fun _ _ _ => rfl, fun _ _ _ => rfl, fun _ _ _ => rfl, fun _ _ _ => rfl, fun _ _ => rfl,
    fun _ _ => rfl, fun _ _ => rfl, fun _ _ => rfl, fun _ _ => rfl, fun _ _ => rfl,
    fun _ _ => rfl, fun _ _ => rfl, fun _ _ => rfl, fun _ _ _ => rfl⟩

end Formal.Cap
