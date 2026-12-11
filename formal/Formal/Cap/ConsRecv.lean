/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Step consistency: receive, reply, signal and wait.** A receive takes a
sender blocked on an endpoint the receiver holds, so the sender acts on the
table of a member (`IpcInv.sendAuth`, `Sep`) and its message is the same in
both states. A reply goes to the caller the reply right names, the same in
both. A signal and a wait read and write the word of a notification the
caller holds.
-/

import Formal.Cap.ConsIpc

namespace Formal.Cap

open St

variable {P : Plat} {D : Pid → Prop} {s t : St}

theorem cons_recv (B : Both P D s t) {c q : Pid} {h hq hq' : Handle} {k k' : Cap}
    {b b' : Badge} {m m' : List Nat} {call call' : Bool} (hc : D (s.ipc.space c))
    (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hs : s.ipc.th q = .sendBlocked k.obj hq b m call)
    (hs' : t.ipc.th q = .sendBlocked k'.obj hq' b' m' call') :
    View D (takePost s c q b m call) (takePost t c q b' m' call') := by
  obtain ⟨k2, h2, e2, -⟩ := B.js.sendAuth q _ _ _ _ _ hs
  have hq : D (s.ipc.space q) := (same_side B.ss ⟨hq, k2, h2, e2⟩ ⟨h, k, hk, rfl⟩).2 hc
  rw [(B.thread hq).2.1, hs] at hs'
  injection hs' with _ _ e1 e2 e3
  subst e1 e2 e3
  refine view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.space
    (fun u hu => ⟨setF_view (B.view.th u hu), setF_view (B.view.inbox u hu), ?_,
      B.view.got u hu⟩) B.view.notif
  cases call
  · exact B.view.replyTo u hu
  · exact setF_view (B.view.replyTo u hu)

theorem cons_reply (B : Both P D s t) {c q q' : Pid} {m : List Nat} (hc : D (s.ipc.space c))
    (hr : s.ipc.replyTo c = some q) (hr' : t.ipc.replyTo c = some q') :
    View D (replyPost s c q m) (replyPost t c q' m) := by
  rw [(B.thread hc).2.2.2.1, hr] at hr'
  cases hr'
  exact view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.space
    (fun u hu => ⟨setF_view (B.view.th u hu), setF_view (B.view.inbox u hu),
      setF_view (B.view.replyTo u hu), B.view.got u hu⟩) B.view.notif

theorem cons_signal (B : Both P D s t) {c : Pid} {h : Handle} {k k' : Cap} {bits : Nat}
    (hc : D (s.ipc.space c)) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hk' : t.lookup ⟨t.ipc.space c, h⟩ = some k') :
    View D (signalPost s k.obj (bits ||| k.badge)) (signalPost t k'.obj (bits ||| k'.badge)) := by
  rw [(B.thread hc).1] at hk'
  obtain ⟨e, -, -, b, -⟩ := B.cap hc hk hk'
  rw [e, b]
  refine view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.space
    (fun u hu => ⟨B.view.th u hu, B.view.inbox u hu, B.view.replyTo u hu, B.view.got u hu⟩)
    (fun q o hq ho => ?_)
  show setF t.ipc.notif k.obj _ o = setF s.ipc.notif k.obj _ o
  rw [setF_apply, setF_apply, B.view.notif q o hq ho, B.view.notif _ k.obj hc ⟨h, k, hk, rfl⟩]

theorem cons_wait (B : Both P D s t) {c : Pid} {h : Handle} {k k' : Cap}
    (hc : D (s.ipc.space c)) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hk' : t.lookup ⟨t.ipc.space c, h⟩ = some k') :
    View D (waitPost s c k.obj) (waitPost t c k'.obj) := by
  rw [(B.thread hc).1] at hk'
  rw [(B.cap hc hk hk').1]
  have hn := B.view.notif _ k.obj hc ⟨h, k, hk, rfl⟩
  refine view_ipc B.view rfl rfl rfl rfl rfl rfl rfl rfl B.view.space
    (fun u hu => ⟨B.view.th u hu, B.view.inbox u hu, B.view.replyTo u hu, ?_⟩)
    (fun q o hq ho => setF_view (B.view.notif q o hq ho))
  show setF t.ipc.got c _ u = setF s.ipc.got c _ u
  rw [setF_apply, setF_apply, B.view.got u hu, hn]

end Formal.Cap
