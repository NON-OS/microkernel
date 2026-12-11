/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency, the IPC calls.** From two states a separated set `D`
sees alike, the same send, receive, reply, signal or wait by a thread of a
member leaves two states `D` sees alike. `view_ipc` reduces a step that
changes only IPC state to its threads and notification words; each call
then writes the same value at the same place in both states, read from what
`D` sees: the capability behind the handle, the sender a receive takes, the
caller a reply answers.
-/

import Formal.Cap.Seen

namespace Formal.Cap

open St

theorem setF_view {α : Type} {f g : Pid → α} {c : Pid} {b : α} {u : Pid} (h : g u = f u) :
    setF g c b u = setF f c b u := by rw [setF_apply, setF_apply, h]

/-- A step that changes only IPC state keeps the view when it keeps the
    threads and notification words of `D` alike. -/
theorem view_ipc {D : Pid → Prop} {s t s' t' : St} (V : View D s t)
    (p1 : s'.procs = s.procs) (p2 : t'.procs = t.procs) (c1 : s'.sched = s.sched)
    (c2 : t'.sched = t.sched) (m1 : s'.mem = s.mem) (m2 : t'.mem = t.mem)
    (d1 : s'.made = s.made) (d2 : t'.made = t.made)
    (hsp : ∀ u, D (s'.ipc.space u) ∨ D (t'.ipc.space u) → t'.ipc.space u = s'.ipc.space u)
    (hth : ∀ u, D (s'.ipc.space u) → t'.ipc.th u = s'.ipc.th u ∧
      t'.ipc.inbox u = s'.ipc.inbox u ∧ t'.ipc.replyTo u = s'.ipc.replyTo u ∧
      t'.ipc.got u = s'.ipc.got u)
    (hno : ∀ q o, D q → Holds s q o → t'.ipc.notif o = s'.ipc.notif o) : View D s' t' := by
  have l1 : ∀ x, s'.lookup x = s.lookup x := fun x => by unfold lookup; rw [p1]
  have l2 : ∀ x, t'.lookup x = t.lookup x := fun x => by unfold lookup; rw [p2]
  have k1 : ∀ q, s'.maskOf q = s.maskOf q := fun q => by unfold maskOf; rw [p1]
  have k2 : ∀ q, t'.maskOf q = t.maskOf q := fun q => by unfold maskOf; rw [p2]
  have hb : ∀ q o, Holds s' q o → Holds s q o := fun q o ⟨h, k, hk, e⟩ => ⟨h, k, l1 _ ▸ hk, e⟩
  exact
    { mask := fun q hq => by rw [k1, k2]; exact V.mask q hq
      table := fun q hq h => by rw [l1, l2]; exact V.table q hq h
      maxLvl := fun q hq hl => by rw [c1, c2]; exact V.maxLvl q hq (k1 q ▸ hl)
      made := fun q hq hl => by rw [d1, d2]; exact V.made q hq (k1 q ▸ hl)
      space := hsp
      th := fun u hu => (hth u hu).1
      inbox := fun u hu => (hth u hu).2.1
      replyTo := fun u hu => (hth u hu).2.2.1
      got := fun u hu => (hth u hu).2.2.2
      notif := fun q o hq h => hno q o hq (hb q o h)
      lvl := fun q o hq h => by rw [c1, c2]; exact V.lvl q o hq (hb q o h)
      sealed := fun q o hq h => by rw [m1, m2]; exact V.sealed q o hq (hb q o h)
      frames := fun q o hq h => by rw [m1, m2]; exact V.frames q o hq (hb q o h)
      maps := fun q o hq h => by rw [m1, m2]; exact V.maps q o hq (hb q o h) }

variable {P : Plat} {D : Pid → Prop} {s t : St}

theorem cons_sendBlock (B : Both P D s t) {c : Pid} {h : Handle} {k k' : Cap} {m : List Nat}
    {call : Bool} (hc : D (s.ipc.space c)) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hk' : t.lookup ⟨t.ipc.space c, h⟩ = some k') :
    View D (sendBlockPost s c k.obj h k.badge m call) (sendBlockPost t c k'.obj h k'.badge m call) := by
  rw [(B.thread hc).1] at hk'
  obtain ⟨e, -, -, b, -⟩ := B.cap hc hk hk'
  rw [e, b]
  exact view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.space
    (fun u hu => ⟨setF_view (B.view.th u hu), B.view.inbox u hu, B.view.replyTo u hu,
      B.view.got u hu⟩) B.view.notif

theorem cons_recvBlock (B : Both P D s t) {c : Pid} {h : Handle} {k k' : Cap}
    (hc : D (s.ipc.space c)) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hk' : t.lookup ⟨t.ipc.space c, h⟩ = some k') :
    View D (recvBlockPost s c k.obj h) (recvBlockPost t c k'.obj h) := by
  rw [(B.thread hc).1] at hk'
  rw [(B.cap hc hk hk').1]
  exact view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.space
    (fun u hu => ⟨setF_view (B.view.th u hu), B.view.inbox u hu, B.view.replyTo u hu,
      B.view.got u hu⟩) B.view.notif

theorem cons_send (B : Both P D s t) {c r : Pid} {h : Handle} {k k' : Cap} {m : List Nat}
    {call : Bool} (hc : D (s.ipc.space c)) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hk' : t.lookup ⟨t.ipc.space c, h⟩ = some k') :
    View D (deliverPost s c r k.badge m call) (deliverPost t c r k'.badge m call) := by
  rw [(B.thread hc).1] at hk'
  rw [(B.cap hc hk hk').2.2.2.1]
  refine view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.space
    (fun u hu => ⟨setF_view (setF_view (B.view.th u hu)), setF_view (B.view.inbox u hu), ?_,
      B.view.got u hu⟩) B.view.notif
  cases call
  · exact B.view.replyTo u hu
  · exact setF_view (B.view.replyTo u hu)

end Formal.Cap
