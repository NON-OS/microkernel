/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Locality of thread states, the frame half of noninterference between capsules
(F-7) over what each thread is doing: the causes a change may have, and the
helpers of `Formal.Cap.ThreadLocality`.

`Ends s s' u`: the step from `s` to `s'` is the end of thread `u`, the exit of
the live process `u` or thread `u` leaving the process it joined or led.

`ThreadCause s s' t`: what may change the state of thread `t`.
- A process acting in `s` is the process of `t`, or holds a capability to an
  object the process of `t` also holds. A send, receive or block is the first;
  a delivery to a blocked receiver, a take from a blocked sender and a wake by
  a delete, move or revoke that emptied the slot `t` blocked through are the
  second.
- `t` waits on a reply from `u`, and the process of `u` acts (the reply) or
  `u` ends (the wait is released).
- `t` itself ends.
-/

import Formal.Cap.TableLocality

namespace Formal.Cap

open St

/-- The step from `s` to `s'` is the end of thread `u`. -/
def Ends (s s' : St) (u : Pid) : Prop :=
  (s.maskOf u ≠ none ∧ s' = exitPost s u) ∨ s' = threadLeavePost s u

/-- What may change the state of thread `t` in a step from `s` to `s'`. -/
def ThreadCause (s s' : St) (t : Pid) : Prop :=
  (∃ c, Acts s c ∧ (c = s.ipc.space t ∨ Shares s c (s.ipc.space t))) ∨
  (∃ u, s.ipc.th t = TState.replyWait u ∧ (Acts s (s.ipc.space u) ∨ Ends s s' u)) ∨
  Ends s s' t

/-- A running thread that reads a slot of its table acts for its process. -/
theorem acts_of_lookup {s : St} {c : Pid} {h : Handle} {k : Cap}
    (hrun : s.ipc.th c = TState.running) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k) :
    Acts s (s.ipc.space c) :=
  ⟨maskOf_of_lookup hk, c, hrun, rfl⟩

/-- A running thread that owes a reply acts for a live process. -/
theorem acts_of_reply {P : Plat} {s : St} (J : IpcInv P s) {c q : Pid}
    (hrun : s.ipc.th c = TState.running) (hrep : s.ipc.replyTo c = some q) :
    Acts s (s.ipc.space c) := by
  refine ⟨fun hm => ?_, c, hrun, rfl⟩
  have h := (J.dead c hm).2
  rw [hrep] at h; cases h

/-- A blocked thread holds, in the table it acts on, the slot it blocked
    through. -/
theorem blocked_slot {P : Plat} {s : St} (J : IpcInv P s) {t : Pid} {h : Handle}
    (hs : (s.ipc.th t).slot = some h) : ∃ k, s.lookup ⟨s.ipc.space t, h⟩ = some k := by
  cases ht : s.ipc.th t with
  | running => rw [ht] at hs; cases hs
  | replyWait u => rw [ht] at hs; cases hs
  | sendBlocked e h' b m call =>
    rw [ht] at hs; cases hs
    obtain ⟨k, hk, -⟩ := J.sendAuth t e h b m call ht
    exact ⟨k, hk⟩
  | recvBlocked e h' =>
    rw [ht] at hs; cases hs
    obtain ⟨k, hk, -⟩ := J.recvAuth t e h ht
    exact ⟨k, hk⟩

/-- A thread a cancel woke was blocked through a slot of its table that the
    step emptied. -/
theorem cancel_table {P : Plat} {s s' : St} (J : IpcInv P s) {t : Pid}
    (hne : s.ipc.th t ≠ (cancelGone s' s.ipc).th t) : TableChanged s s' (s.ipc.space t) := by
  cases hs : (s.ipc.th t).slot with
  | none => exact absurd (by simp [cancelGone, hs]) hne
  | some h =>
    obtain ⟨k, hk⟩ := blocked_slot J hs
    refine ⟨h, fun e => hne ?_⟩
    have hl : (s'.lookup ⟨s.ipc.space t, h⟩).isSome = true := by rw [← e, hk]; rfl
    simp [cancelGone, hs, hl]

end Formal.Cap
