/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

IPC over endpoints and notifications, on the capability core of
`Formal.Cap.Spec`: the invariant every reachable state satisfies, and what it
gives.

* A thread blocked in `send` holds, in the slot it blocked through, an
  endpoint capability with the Send right and the badge it is sending; a
  thread blocked in `receive` holds one with the Receive right. A revoke that
  clears that slot wakes it.
* Every reply right belongs to exactly one caller waiting for it, and the
  caller waits for exactly that server.
* Every message a process receives carries the badge of a Send capability its
  sender held, to an endpoint the receiver held a Receive capability to, or is
  the reply to its own call.
* A notification bit is set only by a holder of a Signal capability to it.
-/

import Formal.Cap.Headline

namespace Formal.Cap

open St

/-- The IPC invariant, per thread: `q` ranges over threads, and a thread
    slots are those of the table it acts on, `s.ipc.space q`. -/
structure IpcInv (P : Plat) (s : St) : Prop where
  sendAuth : ∀ q e h b m call, s.ipc.th q = .sendBlocked e h b m call →
    ∃ k, s.lookup ⟨s.ipc.space q, h⟩ = some k ∧ k.obj = e ∧ k.kind = .endpoint ∧
      has k.rights P.sendRight = true ∧ k.badge = b
  recvAuth : ∀ q e h, s.ipc.th q = .recvBlocked e h →
    ∃ k, s.lookup ⟨s.ipc.space q, h⟩ = some k ∧ k.obj = e ∧ k.kind = .endpoint ∧
      has k.rights P.recvRight = true
  recvFree : ∀ q e h, s.ipc.th q = .recvBlocked e h → s.ipc.replyTo q = none
  replyBack : ∀ srv q, s.ipc.replyTo srv = some q → s.ipc.th q = .replyWait srv
  replyPair : ∀ q srv, s.ipc.th q = .replyWait srv → s.ipc.replyTo srv = some q
  /-- A thread whose table is dead is running and owes no reply. -/
  dead : ∀ p, s.maskOf (s.ipc.space p) = none → s.ipc.th p = .running ∧ s.ipc.replyTo p = none

theorem ipcinv_init (P : Plat) : IpcInv P (init P) where
  sendAuth := by intro q e h b m call hq; cases hq
  recvAuth := by intro q e h hq; cases hq
  recvFree := by intro q e h hq; cases hq
  replyBack := by intro srv q h; cases h
  replyPair := by intro q srv h; cases h
  dead := by intro p _; exact ⟨rfl, rfl⟩

/-! ### Steps that change no IPC state -/

/-- Every occupied slot keeps what it names: the step only fills empty slots
    or rewrites links. -/
def Keeps (s s' : St) : Prop :=
  ∀ x k, s.lookup x = some k →
    ∃ k', s'.lookup x = some k' ∧ k'.obj = k.obj ∧ k'.kind = k.kind ∧
      k'.rights = k.rights ∧ k'.badge = k.badge

theorem keeps_of_eq {s s' : St} (h : ∀ x k, s.lookup x = some k → s'.lookup x = some k) :
    Keeps s s' :=
  fun x k hk => ⟨k, h x k hk, rfl, rfl, rfl, rfl⟩

theorem ipcinv_of_keeps {P : Plat} {s s' : St} (J : IpcInv P s)
    (hth : s'.ipc.th = s.ipc.th) (hre : s'.ipc.replyTo = s.ipc.replyTo)
    (hsp : s'.ipc.space = s.ipc.space) (hk : Keeps s s')
    (hdead : ∀ p, s'.maskOf p = none → s.maskOf p = none) : IpcInv P s' := by
  constructor
  · intro q e h b m call hq
    rw [hth] at hq; rw [hsp]
    obtain ⟨k, h1, h2, h3, h4, h5⟩ := J.sendAuth q e h b m call hq
    obtain ⟨k', h1', o, kd, r, bd⟩ := hk _ k h1
    exact ⟨k', h1', o.trans h2, kd.trans h3, by rw [r]; exact h4, bd.trans h5⟩
  · intro q e h hq
    rw [hth] at hq; rw [hsp]
    obtain ⟨k, h1, h2, h3, h4⟩ := J.recvAuth q e h hq
    obtain ⟨k', h1', o, kd, r, _⟩ := hk _ k h1
    exact ⟨k', h1', o.trans h2, kd.trans h3, by rw [r]; exact h4⟩
  · intro q e h hq; rw [hth] at hq; rw [hre]; exact J.recvFree q e h hq
  · intro srv q h; rw [hre] at h; rw [hth]; exact J.replyBack srv q h
  · intro q srv h; rw [hth] at h; rw [hre]; exact J.replyPair q srv h
  · intro p hp; rw [hsp] at hp; rw [hth, hre]; exact J.dead p (hdead _ hp)

theorem keeps_create {P : Plat} {s : St} {c : Pid} {o : ObjRef} {kind : Kind} {r : Rights}
    {h : Handle} (hl : Lands P s ⟨c, h⟩ (P.classOf o kind)) :
    Keeps s (createPost s c o kind r h) := by
  obtain ⟨m, hm, _, _, he, _⟩ := hl
  apply keeps_of_eq; intro x k hk
  rw [lookup_create (by rw [hm]; simp), if_neg (ne_of_lookup hk he)]; exact hk

theorem keeps_derive {P : Plat} {s : St} {src dst : Slot} {k0 : Cap} {r : Rights}
    {b : Badge} {cls : Nat} (hl : Lands P s dst cls) :
    Keeps s (derivePost s src dst k0 r b) := by
  obtain ⟨m, hm, _, _, he, _⟩ := hl
  apply keeps_of_eq; intro x k hk
  rw [lookup_derive (by rw [hm]; simp), if_neg (ne_of_lookup hk he)]; exact hk

theorem keeps_spawn {s : St} {c child : Pid} {m : Caps} {mc : Caps} {o : ObjRef} {r : Rights}
    {h : Handle} (hm : s.maskOf c = some m) (hch : s.maskOf child = none)
    (he : s.lookup ⟨c, h⟩ = none) :
    Keeps s (spawnPost s c child mc o r h) := by
  have hne : c ≠ child := by intro e; subst e; rw [hm] at hch; cases hch
  apply keeps_of_eq; intro x k hk
  have n1 : x ≠ ⟨c, h⟩ := ne_of_lookup hk he
  have n2 : x.pid ≠ child := by
    intro e; have := maskOf_of_lookup hk; rw [e, hch] at this; exact this rfl
  rw [lookup_spawn (by rw [hm]; simp) hne, if_neg n1, if_neg n2]; exact hk

/-! ### Steps that change IPC state -/

theorem ipcinv_of_same {P : Plat} {s s' : St} (J : IpcInv P s) (hp : s'.procs = s.procs)
    (hth : s'.ipc.th = s.ipc.th) (hre : s'.ipc.replyTo = s.ipc.replyTo)
    (hsp : s'.ipc.space = s.ipc.space) : IpcInv P s' := by
  have L : ∀ x, s'.lookup x = s.lookup x := fun x => by unfold St.lookup; rw [hp]
  have M : ∀ p, s'.maskOf p = s.maskOf p := fun p => by unfold St.maskOf; rw [hp]
  constructor
  · intro q e h b m call hq; rw [hth] at hq; rw [L, hsp]; exact J.sendAuth q e h b m call hq
  · intro q e h hq; rw [hth] at hq; rw [L, hsp]; exact J.recvAuth q e h hq
  · intro q e h hq; rw [hth] at hq; rw [hre]; exact J.recvFree q e h hq
  · intro srv q h; rw [hre] at h; rw [hth]; exact J.replyBack srv q h
  · intro q srv h; rw [hth] at h; rw [hre]; exact J.replyPair q srv h
  · intro p hp'; rw [M, hsp] at hp'; rw [hth, hre]; exact J.dead p hp'

/-- The thread of a live process: the caller of a step. -/
theorem live_of_lookup {s : St} {x : Slot} {k : Cap} (h : s.lookup x = some k) :
    s.maskOf x.pid ≠ none := maskOf_of_lookup h

theorem ipcinv_deliver {P : Plat} {s : St} {c r : Pid} {h hr : Handle} {k : Cap} {m : List Nat}
    {call : Bool} (J : IpcInv P s) (hc : s.ipc.th c = .running) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hrb : s.ipc.th r = .recvBlocked k.obj hr) :
    IpcInv P (deliverPost s c r k.badge m call) := by
  have hrc : r ≠ c := by intro e; subst e; rw [hc] at hrb; cases hrb
  have hr0 : s.ipc.replyTo r = none := J.recvFree r k.obj hr hrb
  have hcl : s.maskOf (s.ipc.space c) ≠ none := live_of_lookup hk
  have hrl : s.maskOf (s.ipc.space r) ≠ none := by
    intro hd; have := (J.dead r hd).1; rw [hrb] at this; cases this
  have L : ∀ x, (deliverPost s c r k.badge m call).lookup x = s.lookup x := fun _ => rfl
  have M : ∀ p, (deliverPost s c r k.badge m call).maskOf p = s.maskOf p := fun _ => rfl
  have TH : ∀ q, (deliverPost s c r k.badge m call).ipc.th q =
      if q = c then (if call then .replyWait r else .running)
      else if q = r then .running else s.ipc.th q := by
    intro q; show setF (setF s.ipc.th r _) c _ q = _; simp only [setF_apply]
  have RE : ∀ q, (deliverPost s c r k.badge m call).ipc.replyTo q =
      if call ∧ q = r then some c else s.ipc.replyTo q := by
    intro q; show (if call then setF s.ipc.replyTo r (some c) else s.ipc.replyTo) q = _
    cases call <;> simp [setF_apply]
  constructor
  · intro q e h' b m' call' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases call <;> simp at hq
    · rw [if_neg e1] at hq
      by_cases e2 : q = r
      · rw [if_pos e2] at hq; cases hq
      · rw [if_neg e2] at hq; rw [L]; exact J.sendAuth q e h' b m' call' hq
  · intro q e h' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases call <;> simp at hq
    · rw [if_neg e1] at hq
      by_cases e2 : q = r
      · rw [if_pos e2] at hq; cases hq
      · rw [if_neg e2] at hq; rw [L]; exact J.recvAuth q e h' hq
  · intro q e h' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases call <;> simp at hq
    · rw [if_neg e1] at hq
      by_cases e2 : q = r
      · rw [if_pos e2] at hq; cases hq
      · rw [if_neg e2] at hq; rw [RE, if_neg (fun h => e2 h.2)]; exact J.recvFree q e h' hq
  · intro srv q hs
    rw [RE] at hs
    by_cases e1 : call = true ∧ srv = r
    · rw [if_pos e1] at hs; cases hs; obtain ⟨hcall, rfl⟩ := e1
      rw [TH, if_pos rfl, hcall]; rfl
    · rw [if_neg e1] at hs
      have h1 := J.replyBack srv q hs
      have hqc : q ≠ c := by intro e; subst e; rw [hc] at h1; cases h1
      have hqr : q ≠ r := by intro e; subst e; rw [hrb] at h1; cases h1
      rw [TH, if_neg hqc, if_neg hqr]; exact h1
  · intro q srv hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq
      subst e1
      by_cases hcall : call = true
      · rw [if_pos hcall] at hq; cases hq; rw [RE, if_pos ⟨hcall, rfl⟩]
      · rw [if_neg hcall] at hq; cases hq
    · rw [if_neg e1] at hq
      by_cases e2 : q = r
      · rw [if_pos e2] at hq; cases hq
      · rw [if_neg e2] at hq
        have h1 := J.replyPair q srv hq
        rw [RE]
        by_cases e3 : call = true ∧ srv = r
        · obtain ⟨_, rfl⟩ := e3; rw [hr0] at h1; cases h1
        · rw [if_neg e3]; exact h1
  · intro p hp
    rw [M] at hp
    obtain ⟨d1, d2⟩ := J.dead p hp
    have hpc : p ≠ c := by intro e; subst e; exact hcl hp
    have hpr : p ≠ r := by intro e; subst e; exact hrl hp
    rw [TH, if_neg hpc, if_neg hpr, RE, if_neg (fun h => hpr h.2)]; exact ⟨d1, d2⟩

theorem ipcinv_sendBlock {P : Plat} {s : St} {c : Pid} {h : Handle} {k : Cap} {m : List Nat}
    {call : Bool} (J : IpcInv P s) (hc : s.ipc.th c = .running) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hkind : k.kind = .endpoint) (hsend : has k.rights P.sendRight = true) :
    IpcInv P (sendBlockPost s c k.obj h k.badge m call) := by
  have hcl : s.maskOf (s.ipc.space c) ≠ none := live_of_lookup hk
  have L : ∀ x, (sendBlockPost s c k.obj h k.badge m call).lookup x = s.lookup x := fun _ => rfl
  have M : ∀ p, (sendBlockPost s c k.obj h k.badge m call).maskOf p = s.maskOf p := fun _ => rfl
  have TH : ∀ q, (sendBlockPost s c k.obj h k.badge m call).ipc.th q =
      if q = c then .sendBlocked k.obj h k.badge m call else s.ipc.th q := fun _ => rfl
  have RE : (sendBlockPost s c k.obj h k.badge m call).ipc.replyTo = s.ipc.replyTo := rfl
  constructor
  · intro q e h' b m' call' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases hq; subst e1; rw [L]; exact ⟨k, hk, rfl, hkind, hsend, rfl⟩
    · rw [if_neg e1] at hq; rw [L]; exact J.sendAuth q e h' b m' call' hq
  · intro q e h' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases hq
    · rw [if_neg e1] at hq; rw [L]; exact J.recvAuth q e h' hq
  · intro q e h' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases hq
    · rw [if_neg e1] at hq; rw [RE]; exact J.recvFree q e h' hq
  · intro srv q hs
    rw [RE] at hs
    have h1 := J.replyBack srv q hs
    have hqc : q ≠ c := by intro e; subst e; rw [hc] at h1; cases h1
    rw [TH, if_neg hqc]; exact h1
  · intro q srv hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases hq
    · rw [if_neg e1] at hq; rw [RE]; exact J.replyPair q srv hq
  · intro p hp
    rw [M] at hp
    have hpc : p ≠ c := by intro e; subst e; exact hcl hp
    rw [TH, if_neg hpc, RE]; exact J.dead p hp

theorem ipcinv_take {P : Plat} {s : St} {c q : Pid} {h hq : Handle} {k : Cap} {b : Badge}
    {m : List Nat} {call : Bool} (J : IpcInv P s) (hc : s.ipc.th c = .running)
    (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k) (hfree : s.ipc.replyTo c = none)
    (hqs : s.ipc.th q = .sendBlocked k.obj hq b m call) :
    IpcInv P (takePost s c q b m call) := by
  have hqc : q ≠ c := by intro e; subst e; rw [hc] at hqs; cases hqs
  have hcl : s.maskOf (s.ipc.space c) ≠ none := live_of_lookup hk
  have hql : s.maskOf (s.ipc.space q) ≠ none := by
    intro hd; have := (J.dead q hd).1; rw [hqs] at this; cases this
  have L : ∀ x, (takePost s c q b m call).lookup x = s.lookup x := fun _ => rfl
  have M : ∀ p, (takePost s c q b m call).maskOf p = s.maskOf p := fun _ => rfl
  have TH : ∀ x, (takePost s c q b m call).ipc.th x =
      if x = q then (if call then .replyWait c else .running) else s.ipc.th x := fun _ => rfl
  have RE : ∀ x, (takePost s c q b m call).ipc.replyTo x =
      if call ∧ x = c then some q else s.ipc.replyTo x := by
    intro x; show (if call then setF s.ipc.replyTo c (some q) else s.ipc.replyTo) x = _
    cases call <;> simp [setF_apply]
  constructor
  · intro x e h' b' m' call' hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx; cases call <;> simp at hx
    · rw [if_neg e1] at hx; rw [L]; exact J.sendAuth x e h' b' m' call' hx
  · intro x e h' hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx; cases call <;> simp at hx
    · rw [if_neg e1] at hx; rw [L]; exact J.recvAuth x e h' hx
  · intro x e h' hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx; cases call <;> simp at hx
    · rw [if_neg e1] at hx
      have hxc : x ≠ c := by intro e; subst e; rw [hc] at hx; cases hx
      rw [RE, if_neg (fun h => hxc h.2)]; exact J.recvFree x e h' hx
  · intro srv x hs
    rw [RE] at hs
    by_cases e1 : call = true ∧ srv = c
    · rw [if_pos e1] at hs; cases hs; obtain ⟨hcall, rfl⟩ := e1
      rw [TH, if_pos rfl, hcall]; rfl
    · rw [if_neg e1] at hs
      have h1 := J.replyBack srv x hs
      have hxq : x ≠ q := by intro e; subst e; rw [hqs] at h1; cases h1
      rw [TH, if_neg hxq]; exact h1
  · intro x srv hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx
      subst e1
      by_cases hcall : call = true
      · rw [if_pos hcall] at hx; cases hx; rw [RE, if_pos ⟨hcall, rfl⟩]
      · rw [if_neg hcall] at hx; cases hx
    · rw [if_neg e1] at hx
      have h1 := J.replyPair x srv hx
      rw [RE]
      by_cases e3 : call = true ∧ srv = c
      · obtain ⟨_, rfl⟩ := e3; rw [hfree] at h1; cases h1
      · rw [if_neg e3]; exact h1
  · intro p hp
    rw [M] at hp
    obtain ⟨d1, d2⟩ := J.dead p hp
    have hpq : p ≠ q := by intro e; subst e; exact hql hp
    have hpc : p ≠ c := by intro e; subst e; exact hcl hp
    rw [TH, if_neg hpq, RE, if_neg (fun h => hpc h.2)]; exact ⟨d1, d2⟩

theorem ipcinv_recvBlock {P : Plat} {s : St} {c : Pid} {h : Handle} {k : Cap}
    (J : IpcInv P s) (hc : s.ipc.th c = .running) (hk : s.lookup ⟨s.ipc.space c, h⟩ = some k)
    (hkind : k.kind = .endpoint) (hrecv : has k.rights P.recvRight = true)
    (hfree : s.ipc.replyTo c = none) :
    IpcInv P (recvBlockPost s c k.obj h) := by
  have hcl : s.maskOf (s.ipc.space c) ≠ none := live_of_lookup hk
  have L : ∀ x, (recvBlockPost s c k.obj h).lookup x = s.lookup x := fun _ => rfl
  have M : ∀ p, (recvBlockPost s c k.obj h).maskOf p = s.maskOf p := fun _ => rfl
  have TH : ∀ q, (recvBlockPost s c k.obj h).ipc.th q =
      if q = c then .recvBlocked k.obj h else s.ipc.th q := fun _ => rfl
  have RE : (recvBlockPost s c k.obj h).ipc.replyTo = s.ipc.replyTo := rfl
  constructor
  · intro q e h' b m' call' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases hq
    · rw [if_neg e1] at hq; rw [L]; exact J.sendAuth q e h' b m' call' hq
  · intro q e h' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases hq; subst e1; rw [L]; exact ⟨k, hk, rfl, hkind, hrecv⟩
    · rw [if_neg e1] at hq; rw [L]; exact J.recvAuth q e h' hq
  · intro q e h' hq
    rw [TH] at hq
    by_cases e1 : q = c
    · subst e1; rw [RE]; exact hfree
    · rw [if_neg e1] at hq; rw [RE]; exact J.recvFree q e h' hq
  · intro srv q hs
    rw [RE] at hs
    have h1 := J.replyBack srv q hs
    have hqc : q ≠ c := by intro e; subst e; rw [hc] at h1; cases h1
    rw [TH, if_neg hqc]; exact h1
  · intro q srv hq
    rw [TH] at hq
    by_cases e1 : q = c
    · rw [if_pos e1] at hq; cases hq
    · rw [if_neg e1] at hq; rw [RE]; exact J.replyPair q srv hq
  · intro p hp
    rw [M] at hp
    have hpc : p ≠ c := by intro e; subst e; exact hcl hp
    rw [TH, if_neg hpc, RE]; exact J.dead p hp

theorem ipcinv_reply {P : Plat} {s : St} {c q : Pid} {m : List Nat} (J : IpcInv P s)
    (hc : s.ipc.th c = .running) (hrq : s.ipc.replyTo c = some q) :
    IpcInv P (replyPost s c q m) := by
  have hqw : s.ipc.th q = .replyWait c := J.replyBack c q hrq
  have hqc : q ≠ c := by intro e; subst e; rw [hc] at hqw; cases hqw
  have hcl : s.maskOf (s.ipc.space c) ≠ none := by
    intro hd; have := (J.dead c hd).2; rw [hrq] at this; cases this
  have hql : s.maskOf (s.ipc.space q) ≠ none := by
    intro hd; have := (J.dead q hd).1; rw [hqw] at this; cases this
  have L : ∀ x, (replyPost s c q m).lookup x = s.lookup x := fun _ => rfl
  have M : ∀ p, (replyPost s c q m).maskOf p = s.maskOf p := fun _ => rfl
  have TH : ∀ x, (replyPost s c q m).ipc.th x = if x = q then .running else s.ipc.th x :=
    fun _ => rfl
  have RE : ∀ x, (replyPost s c q m).ipc.replyTo x = if x = c then none else s.ipc.replyTo x :=
    fun _ => rfl
  constructor
  · intro x e h' b m' call' hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx; cases hx
    · rw [if_neg e1] at hx; rw [L]; exact J.sendAuth x e h' b m' call' hx
  · intro x e h' hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx; cases hx
    · rw [if_neg e1] at hx; rw [L]; exact J.recvAuth x e h' hx
  · intro x e h' hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx; cases hx
    · rw [if_neg e1] at hx; rw [RE]; split
      · rfl
      · exact J.recvFree x e h' hx
  · intro srv x hs
    rw [RE] at hs
    by_cases e1 : srv = c
    · rw [if_pos e1] at hs; cases hs
    · rw [if_neg e1] at hs
      have h1 := J.replyBack srv x hs
      have hxq : x ≠ q := by intro e; subst e; rw [hqw] at h1; cases h1; exact e1 rfl
      rw [TH, if_neg hxq]; exact h1
  · intro x srv hx
    rw [TH] at hx
    by_cases e1 : x = q
    · rw [if_pos e1] at hx; cases hx
    · rw [if_neg e1] at hx
      have h1 := J.replyPair x srv hx
      have hsc : srv ≠ c := by
        intro e; subst e; rw [hrq] at h1; cases h1; exact e1 rfl
      rw [RE, if_neg hsc]; exact h1
  · intro p hp
    rw [M] at hp
    obtain ⟨d1, d2⟩ := J.dead p hp
    have hpq : p ≠ q := by intro e; subst e; exact hql hp
    have hpc : p ≠ c := by intro e; subst e; exact hcl hp
    rw [TH, if_neg hpq, RE, if_neg hpc]; exact ⟨d1, d2⟩

/-- A step that may empty slots and wakes every thread blocked through one it
    emptied (`cancelGone`): delete, move, revoke. Every slot still occupied
    keeps its object, kind, rights and badge; masks and the threads' tables
    are unchanged. -/
theorem ipcinv_cancel {P : Plat} {s s' : St} (J : IpcInv P s)
    (hipc : s'.ipc = cancelGone s' s.ipc) (hm : ∀ p, s'.maskOf p = s.maskOf p)
    (same : ∀ x k k', s.lookup x = some k → s'.lookup x = some k' →
      k'.obj = k.obj ∧ k'.kind = k.kind ∧ k'.rights = k.rights ∧ k'.badge = k.badge) :
    IpcInv P s' := by
  have TH : ∀ q, s'.ipc.th q = (cancelGone s' s.ipc).th q := by intro q; rw [hipc]
  have RE : s'.ipc.replyTo = s.ipc.replyTo := by rw [hipc]; rfl
  have SP : s'.ipc.space = s.ipc.space := by rw [hipc]; rfl
  -- after the step a thread is woken, or is as it was and still holds its slot
  have key : ∀ q, s'.ipc.th q = .running ∨ (s'.ipc.th q = s.ipc.th q ∧
      ∀ h, (s.ipc.th q).slot = some h → (s'.lookup ⟨s.ipc.space q, h⟩).isSome = true) := by
    intro q
    rw [TH]; simp only [cancelGone]
    split
    · next h0 hs =>
      split
      · next hsome => exact Or.inr ⟨rfl, fun h e => by rw [hs] at e; cases e; exact hsome⟩
      · exact Or.inl rfl
    · next hs => exact Or.inr ⟨rfl, fun h e => by rw [hs] at e; cases e⟩
  -- a thread not blocked through a slot is untouched
  have noslot : ∀ q, (s.ipc.th q).slot = none → s'.ipc.th q = s.ipc.th q := by
    intro q hs; rw [TH]; simp only [cancelGone, hs]
  -- what a surviving slot holds now names what it named before
  have back : ∀ x k, s.lookup x = some k → (s'.lookup x).isSome = true →
      ∃ k', s'.lookup x = some k' ∧ k'.obj = k.obj ∧ k'.kind = k.kind ∧
        k'.rights = k.rights ∧ k'.badge = k.badge := by
    intro x k hk hsome
    cases h' : s'.lookup x with
    | none => rw [h'] at hsome; cases hsome
    | some k' => exact ⟨k', rfl, same x k k' hk h'⟩
  constructor
  · intro q e h b m call hq
    rw [SP]
    rcases key q with hr | ⟨heq, hsl⟩
    · rw [hr] at hq; cases hq
    · rw [heq] at hq
      obtain ⟨k, h1, h2, h3, h4, h5⟩ := J.sendAuth q e h b m call hq
      obtain ⟨k', h1', o, kd, r, bd⟩ := back _ k h1 (hsl h (by rw [hq]; rfl))
      exact ⟨k', h1', o.trans h2, kd.trans h3, by rw [r]; exact h4, bd.trans h5⟩
  · intro q e h hq
    rw [SP]
    rcases key q with hr | ⟨heq, hsl⟩
    · rw [hr] at hq; cases hq
    · rw [heq] at hq
      obtain ⟨k, h1, h2, h3, h4⟩ := J.recvAuth q e h hq
      obtain ⟨k', h1', o, kd, r, _⟩ := back _ k h1 (hsl h (by rw [hq]; rfl))
      exact ⟨k', h1', o.trans h2, kd.trans h3, by rw [r]; exact h4⟩
  · intro q e h hq
    rcases key q with hr | ⟨heq, _⟩
    · rw [hr] at hq; cases hq
    · rw [heq] at hq; rw [RE]; exact J.recvFree q e h hq
  · intro srv q hs
    rw [RE] at hs
    have h1 := J.replyBack srv q hs
    rw [noslot q (by rw [h1]; rfl)]; exact h1
  · intro q srv hq
    rcases key q with hr | ⟨heq, _⟩
    · rw [hr] at hq; cases hq
    · rw [heq] at hq; rw [RE]; exact J.replyPair q srv hq
  · intro p hp
    rw [SP, hm] at hp
    obtain ⟨d1, d2⟩ := J.dead p hp
    exact ⟨by rw [noslot p (by rw [d1]; rfl)]; exact d1, by rw [RE]; exact d2⟩

theorem ipcinv_revoke {P : Plat} {s s' : St} {a : Slot} (J : IpcInv P s)
    (R : RevokePost s s' a) : IpcInv P s' :=
  ipcinv_cancel J R.ipc R.mask (fun x k k' hk hk' => by
    have := R.sub x k' hk'; rw [hk] at this; cases this; exact ⟨rfl, rfl, rfl, rfl⟩)

theorem ipcinv_delete {P : Plat} {s : St} {x0 : Slot} {k0 : Cap} (J : IpcInv P s)
    (hk0 : s.lookup x0 = some k0) : IpcInv P (deletePost s x0 k0) :=
  ipcinv_cancel J rfl (maskOf_delete s x0 k0) (fun x k k' hk hk' => by
    rw [lookup_delete (maskOf_of_lookup hk0)] at hk'
    split at hk'
    · cases hk'
    · rw [hk] at hk'; cases hk'
      exact ⟨reparent_obj _ _ _, reparent_kind _ _ _, reparent_rights _ _ _, reparent_badge _ _ _⟩)

theorem ipcinv_move {P : Plat} {s : St} {src dst : Slot} {k0 : Cap} (J : IpcInv P s)
    (hk0 : s.lookup src = some k0) (hd : s.maskOf dst.pid ≠ none) (he : s.lookup dst = none) :
    IpcInv P (movePost s src dst k0) :=
  ipcinv_cancel J rfl (maskOf_move s src dst k0) (fun x k k' hk hk' => by
    rw [lookup_move hd (maskOf_of_lookup hk0)] at hk'
    split at hk'
    · rename_i e; subst e; rw [he] at hk; cases hk
    · split at hk'
      · cases hk'
      · rw [hk] at hk'; cases hk'
        exact ⟨reparent_obj _ _ _, reparent_kind _ _ _, reparent_rights _ _ _, reparent_badge _ _ _⟩)

theorem ipcinv_exit {P : Plat} {s : St} {p : Pid} (J : IpcInv P s)
    (hpj : s.ipc.th p = .running ∧ ∀ u, s.ipc.space u = p → u = p)
    (hempty : ∀ h, s.lookup ⟨p, h⟩ = none) : IpcInv P (exitPost s p) := by
  have hp := hpj.1
  have L := lookup_exit s p
  have M := maskOf_exit s p
  have TH : ∀ q, (exitPost s p).ipc.th q =
      if q = p ∨ s.ipc.th q = .replyWait p then .running else s.ipc.th q := fun _ => rfl
  have RE : ∀ q, (exitPost s p).ipc.replyTo q = if q = p then none else s.ipc.replyTo q :=
    fun _ => rfl
  have notp : ∀ q h k, s.lookup ⟨q, h⟩ = some k → q ≠ p := by
    intro q h k hk e; subst e; rw [hempty] at hk; cases hk
  constructor
  · intro q e h b m call hq
    rw [TH] at hq
    split at hq
    · cases hq
    · obtain ⟨k, h1, h2⟩ := J.sendAuth q e h b m call hq
      refine ⟨k, ?_, h2⟩
      change (exitPost s p).lookup ⟨s.ipc.space q, h⟩ = some k
      rw [L, if_neg (notp _ h k h1)]; exact h1
  · intro q e h hq
    rw [TH] at hq
    split at hq
    · cases hq
    · obtain ⟨k, h1, h2⟩ := J.recvAuth q e h hq
      refine ⟨k, ?_, h2⟩
      change (exitPost s p).lookup ⟨s.ipc.space q, h⟩ = some k
      rw [L, if_neg (notp _ h k h1)]; exact h1
  · intro q e h hq
    rw [TH] at hq
    split at hq
    · cases hq
    · rename_i hn
      rw [RE, if_neg (fun e => hn (Or.inl e))]; exact J.recvFree q e h hq
  · intro srv q hs
    rw [RE] at hs
    split at hs
    · cases hs
    · rename_i hsp
      have h1 := J.replyBack srv q hs
      have hqp : q ≠ p := by intro e; subst e; rw [hp] at h1; cases h1
      rw [TH, if_neg]; exact h1
      intro hor; rcases hor with e | e
      · exact hqp e
      · rw [h1] at e; cases e; exact hsp rfl
  · intro q srv hq
    rw [TH] at hq
    split at hq
    · cases hq
    · rename_i hn
      have h1 := J.replyPair q srv hq
      have hsp : srv ≠ p := by intro e; subst e; exact hn (Or.inr hq)
      rw [RE, if_neg hsp]; exact h1
  · intro q hq
    change (exitPost s p).maskOf (s.ipc.space q) = none at hq
    rw [M] at hq
    by_cases e : q = p
    · subst e; rw [TH, RE]; simp
    · have hsq : s.ipc.space q ≠ p := fun e' => e (hpj.2 q e')
      rw [if_neg hsq] at hq
      obtain ⟨d1, d2⟩ := J.dead q hq
      rw [TH, RE, if_neg e]
      refine ⟨?_, d2⟩
      split
      · rfl
      · exact d1

theorem ipcinv_threadJoin {P : Plat} {s : St} {c t : Pid} (J : IpcInv P s) (hc : Acts s c)
    (hfr : Fresh s t) : IpcInv P (threadJoinPost s c t) := by
  have tdead : s.maskOf (s.ipc.space t) = none := by rw [hfr.1]; exact hfr.2
  obtain ⟨trun, tfree⟩ := J.dead t tdead
  have L : ∀ x, (threadJoinPost s c t).lookup x = s.lookup x := fun _ => rfl
  have M : ∀ p, (threadJoinPost s c t).maskOf p = s.maskOf p := fun _ => rfl
  have TH : ∀ q, (threadJoinPost s c t).ipc.th q = if q = t then .running else s.ipc.th q :=
    fun q => by show setF s.ipc.th t _ q = _; rw [setF_apply]
  have RE : ∀ q, (threadJoinPost s c t).ipc.replyTo q = if q = t then none else s.ipc.replyTo q :=
    fun q => by show setF s.ipc.replyTo t none q = _; rw [setF_apply]
  have SP : ∀ q, (threadJoinPost s c t).ipc.space q = if q = t then c else s.ipc.space q :=
    fun q => by show setF s.ipc.space t c q = _; rw [setF_apply]
  constructor
  · intro q e h b m call hq
    rw [TH] at hq; split at hq
    · cases hq
    · rename_i e1; rw [SP, if_neg e1, L]; exact J.sendAuth q e h b m call hq
  · intro q e h hq
    rw [TH] at hq; split at hq
    · cases hq
    · rename_i e1; rw [SP, if_neg e1, L]; exact J.recvAuth q e h hq
  · intro q e h hq
    rw [TH] at hq; split at hq
    · cases hq
    · rename_i e1; rw [RE, if_neg e1]; exact J.recvFree q e h hq
  · intro srv q hs
    rw [RE] at hs; split at hs
    · cases hs
    · have h1 := J.replyBack srv q hs
      have hqt : q ≠ t := by intro e; subst e; rw [trun] at h1; cases h1
      rw [TH, if_neg hqt]; exact h1
  · intro q srv hq
    rw [TH] at hq; split at hq
    · cases hq
    · have h1 := J.replyPair q srv hq
      have hst : srv ≠ t := by intro e; subst e; rw [tfree] at h1; cases h1
      rw [RE, if_neg hst]; exact h1
  · intro p hp
    rw [SP, M] at hp
    split at hp
    · exact absurd hp hc.1
    · rename_i e1; obtain ⟨d1, d2⟩ := J.dead p hp; rw [TH, RE, if_neg e1, if_neg e1]; exact ⟨d1, d2⟩

theorem ipcinv_threadLeave {P : Plat} {s : St} {t : Pid} (J : IpcInv P s) :
    IpcInv P (threadLeavePost s t) := by
  have L : ∀ x, (threadLeavePost s t).lookup x = s.lookup x := fun _ => rfl
  have M : ∀ p, (threadLeavePost s t).maskOf p = s.maskOf p := fun _ => rfl
  have TH : ∀ q, (threadLeavePost s t).ipc.th q =
      if q = t ∨ s.ipc.th q = .replyWait t then .running else s.ipc.th q := fun _ => rfl
  have RE : ∀ q, (threadLeavePost s t).ipc.replyTo q =
      if q = t ∨ s.ipc.replyTo q = some t then none else s.ipc.replyTo q := fun _ => rfl
  have SP : ∀ q, (threadLeavePost s t).ipc.space q = if q = t then t else s.ipc.space q :=
    fun q => by show setF s.ipc.space t t q = _; rw [setF_apply]
  constructor
  · intro q e h b m call hq
    rw [TH] at hq; split at hq
    · cases hq
    · rename_i e1
      have hqt : q ≠ t := fun e => e1 (Or.inl e)
      rw [SP, if_neg hqt, L]; exact J.sendAuth q e h b m call hq
  · intro q e h hq
    rw [TH] at hq; split at hq
    · cases hq
    · rename_i e1
      have hqt : q ≠ t := fun e => e1 (Or.inl e)
      rw [SP, if_neg hqt, L]; exact J.recvAuth q e h hq
  · intro q e h hq
    rw [TH] at hq; split at hq
    · cases hq
    · rename_i e1
      have hqt : q ≠ t := fun e => e1 (Or.inl e)
      have h0 := J.recvFree q e h hq
      have hn : ¬ (q = t ∨ s.ipc.replyTo q = some t) := by
        rintro (e | e)
        · exact hqt e
        · rw [h0] at e; cases e
      rw [RE, if_neg hn, h0]
  · intro srv q hs
    rw [RE] at hs; split at hs
    · cases hs
    · rename_i e1
      have hst : srv ≠ t := fun e => e1 (Or.inl e)
      have hqt : q ≠ t := by intro e; subst e; exact e1 (Or.inr hs)
      have h1 := J.replyBack srv q hs
      have hn : ¬ (q = t ∨ s.ipc.th q = .replyWait t) := by
        rintro (e | e)
        · exact hqt e
        · rw [h1] at e; cases e; exact hst rfl
      rw [TH, if_neg hn]; exact h1
  · intro q srv hq
    rw [TH] at hq; split at hq
    · cases hq
    · rename_i e1
      have hqt : q ≠ t := fun e => e1 (Or.inl e)
      have hst : srv ≠ t := by intro e; subst e; exact e1 (Or.inr hq)
      have h1 := J.replyPair q srv hq
      have hn : ¬ (srv = t ∨ s.ipc.replyTo srv = some t) := by
        rintro (e | e)
        · exact hst e
        · rw [h1] at e; cases e; exact hqt rfl
      rw [RE, if_neg hn]; exact h1
  · intro p hp
    rw [SP, M] at hp
    by_cases e1 : p = t
    · subst e1; rw [TH, RE]; simp
    · rw [if_neg e1] at hp
      obtain ⟨d1, d2⟩ := J.dead p hp
      rw [TH, RE]
      constructor
      · split
        · rfl
        · exact d1
      · split
        · rfl
        · exact d2

/-! ### Every reachable state -/

theorem ipcinv_step {P : Plat} {s s' : St} (_I : Inv P s) (J : IpcInv P s) (st : Step P s s') :
    IpcInv P s' := by
  cases st with
  | create c o kind r h _ _ hl =>
    obtain ⟨m, hm, _⟩ := hl
    exact ipcinv_of_keeps J rfl rfl rfl (keeps_create ⟨m, hm, by assumption⟩)
      (fun p hp => by rw [maskOf_create] at hp; exact hp)
  | copy c hs k hd r _ _ hl =>
    exact ipcinv_of_keeps J rfl rfl rfl (keeps_derive hl)
      (fun p hp => by rw [maskOf_derive] at hp; exact hp)
  | mint c hs k hd r b _ _ _ _ hl =>
    exact ipcinv_of_keeps J rfl rfl rfl (keeps_derive hl)
      (fun p hp => by rw [maskOf_derive] at hp; exact hp)
  | transfer c he ke hs k dst hr _ _ _ _ _ _ hl =>
    exact ipcinv_of_keeps J rfl rfl rfl (keeps_derive hl)
      (fun p hp => by rw [maskOf_derive] at hp; exact hp)
  | move c hs k hd hk hl =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    exact ipcinv_move J hk (by rw [hm]; simp) he
  | delete c h k hk => exact ipcinv_delete J hk
  | revoke s' c h k _ R _ => exact ipcinv_revoke J R
  | spawn c m child verified o r h hm _ hch _ _ _ he =>
    refine ipcinv_of_keeps J rfl rfl rfl (keeps_spawn hm hch.2 he) (fun p hp => ?_)
    rw [maskOf_spawn] at hp
    split at hp
    · cases hp
    · exact hp
  | exit p _ hempty hp => exact ipcinv_exit J hp hempty
  | send c h k r hr m call hc hk _ _ hrb => exact ipcinv_deliver J hc hk hrb
  | sendBlock c h k m call hc hk hkind hsend => exact ipcinv_sendBlock J hc hk hkind hsend
  | recv c h k q hq b m call hc hk _ _ hfree hqs => exact ipcinv_take J hc hk hfree hqs
  | recvBlock c h k hc hk hkind hrecv hfree => exact ipcinv_recvBlock J hc hk hkind hrecv hfree
  | reply c q m hc hrq => exact ipcinv_reply J hc hrq
  | signal => exact ipcinv_of_same J rfl rfl rfl rfl
  | wait => exact ipcinv_of_same J rfl rfl rfl rfl
  | memCreate c o r h fs _ hl =>
    obtain ⟨m, hm, _⟩ := hl
    exact ipcinv_of_keeps J rfl rfl rfl (keeps_create (r := r) (kind := .memoryObject)
      ⟨m, hm, by assumption⟩)
      (fun p hp => by change (createPost s c o .memoryObject r h).maskOf p = _ at hp
                      rw [maskOf_create] at hp; exact hp)
  | asMap => exact ipcinv_of_same J rfl rfl rfl rfl
  | asUnmap => exact ipcinv_of_same J rfl rfl rfl rfl
  | memSeal => exact ipcinv_of_same J rfl rfl rfl rfl
  | setPrio => exact ipcinv_of_same J rfl rfl rfl rfl
  | maskSet q m0 =>
    refine ipcinv_of_keeps J rfl rfl rfl
      (keeps_of_eq fun x k h => by rw [lookup_maskSetPost]; exact h) (fun p hp => ?_)
    rw [maskOf_maskSetPost] at hp
    split at hp
    · cases e : s.maskOf p <;> simp_all
    · exact hp
  | threadJoin c t hc hfr => exact ipcinv_threadJoin J hc hfr
  | threadLeave t _ => exact ipcinv_threadLeave J
  | threadLeaveLeader t _ _ => exact ipcinv_threadLeave J

theorem ipcinv_reachable {P : Plat} {s : St} (h : Reachable P s) : IpcInv P s := by
  induction h with
  | boot => exact ipcinv_init P
  | step hr st ih => exact ipcinv_step (inv_reachable hr) ih st

/-! ### What the invariant gives -/

/-- **A blocked sender holds what it sends with.** -/
theorem blocked_sender_holds_send {P : Plat} {s : St} (hr : Reachable P s) {q : Pid} {e : ObjRef}
    {h : Handle} {b : Badge} {m : List Nat} {call : Bool}
    (hq : s.ipc.th q = .sendBlocked e h b m call) :
    ∃ k, s.lookup ⟨s.ipc.space q, h⟩ = some k ∧ k.obj = e ∧ k.kind = .endpoint ∧
      has k.rights P.sendRight = true ∧ k.badge = b :=
  (ipcinv_reachable hr).sendAuth q e h b m call hq

/-- **A reply goes only to the caller that is waiting for it.** -/
theorem reply_only_to_caller {P : Plat} {s : St} (hr : Reachable P s) {srv q : Pid}
    (h : s.ipc.replyTo srv = some q) : s.ipc.th q = .replyWait srv :=
  (ipcinv_reachable hr).replyBack srv q h

/-- **A reply right is used once.** -/
theorem reply_once (s : St) (c q : Pid) (m : List Nat) : (replyPost s c q m).ipc.replyTo c = none := by
  show setF s.ipc.replyTo c none c = none; simp

/-- **Every message is authorised.** A message a step puts in a process inbox
    is either the reply to the call of that process, or carries the badge of a
    Send capability its sender held, to an endpoint the receiver held a
    Receive capability to. -/
theorem delivery_authorized {P : Plat} {s s' : St} (J : IpcInv P s) (st : Step P s s')
    {r q : Pid} {b : Badge} {m : List Nat} (hnew : s'.ipc.inbox r = some (q, b, m))
    (hold : s.ipc.inbox r ≠ some (q, b, m)) :
    (b = 0 ∧ s.ipc.replyTo q = some r) ∨
    ∃ hq kq hr kr, s.lookup ⟨s.ipc.space q, hq⟩ = some kq ∧ kq.kind = .endpoint ∧
      has kq.rights P.sendRight = true ∧ kq.badge = b ∧
      s.lookup ⟨s.ipc.space r, hr⟩ = some kr ∧ kr.obj = kq.obj ∧ kr.kind = .endpoint ∧
      has kr.rights P.recvRight = true := by
  cases st with
  | send c h k r0 hr0 m0 call hc hk hkind hsend hrb =>
    change setF s.ipc.inbox r0 (some (c, k.badge, m0)) r = _ at hnew
    rw [setF_apply] at hnew
    split at hnew
    · rename_i e; subst e; cases hnew
      obtain ⟨kr, h1, h2, h3, h4⟩ := J.recvAuth r k.obj hr0 hrb
      exact Or.inr ⟨h, k, hr0, kr, hk, hkind, hsend, rfl, h1, h2, h3, h4⟩
    · exact absurd hnew hold
  | recv c h k q0 hq0 b0 m0 call hc hk hkind hrecv _ hqs =>
    change setF s.ipc.inbox c (some (q0, b0, m0)) r = _ at hnew
    rw [setF_apply] at hnew
    split at hnew
    · rename_i e; subst e; cases hnew
      obtain ⟨kq, h1, h2, h3, h4, h5⟩ := J.sendAuth q k.obj hq0 b m call hqs
      exact Or.inr ⟨hq0, kq, h, k, h1, h3, h4, h5, hk, h2.symm, hkind, hrecv⟩
    · exact absurd hnew hold
  | reply c q0 m0 hc hrq =>
    change setF s.ipc.inbox q0 (some (c, 0, m0)) r = _ at hnew
    rw [setF_apply] at hnew
    split at hnew
    · rename_i e; subst e; cases hnew; exact Or.inl ⟨rfl, hrq⟩
    · exact absurd hnew hold
  | revoke s' c h k _ R _ =>
    have : s'.ipc.inbox = s.ipc.inbox := by rw [R.ipc]; rfl
    rw [this] at hnew; exact absurd hnew hold
  | create | copy | mint | transfer | move | delete | spawn | exit | sendBlock | recvBlock
    | signal | wait | memCreate | asMap | asUnmap | memSeal | setPrio | maskSet =>
    change s.ipc.inbox r = _ at hnew; exact absurd hnew hold
  | threadJoin c t =>
    change setF s.ipc.inbox t none r = _ at hnew
    rw [setF_apply] at hnew; split at hnew
    · cases hnew
    · exact absurd hnew hold
  | threadLeave t _ =>
    change setF s.ipc.inbox t none r = _ at hnew
    rw [setF_apply] at hnew; split at hnew
    · cases hnew
    · exact absurd hnew hold
  | threadLeaveLeader t _ _ =>
    change setF s.ipc.inbox t none r = _ at hnew
    rw [setF_apply] at hnew; split at hnew
    · cases hnew
    · exact absurd hnew hold

/-- **Only a Signal holder sets a notification bit.** -/
theorem notification_authorized {P : Plat} {s s' : St} (st : Step P s s') {o : ObjRef} {i : Nat}
    (hnew : has (s'.ipc.notif o) i = true) (hold : has (s.ipc.notif o) i = false) :
    ∃ x k, s.lookup x = some k ∧ k.obj = o ∧ k.kind = .notification ∧
      has k.rights P.signalRight = true := by
  cases st with
  | signal c h k bits hc hk hkind hsig =>
    change has (setF s.ipc.notif k.obj (s.ipc.notif k.obj ||| (bits ||| k.badge)) o) i = true at hnew
    rw [setF_apply] at hnew
    split at hnew
    · rename_i e; subst e; exact ⟨_, k, hk, rfl, hkind, hsig⟩
    · rw [hnew] at hold; cases hold
  | wait c h k hc hk _ _ =>
    change has (setF s.ipc.notif k.obj 0 o) i = true at hnew
    rw [setF_apply] at hnew
    split at hnew
    · rw [has_zero] at hnew; cases hnew
    · rw [hnew] at hold; cases hold
  | revoke s' c h k _ R _ =>
    have : s'.ipc.notif = s.ipc.notif := by rw [R.ipc]; rfl
    rw [this, hold] at hnew; cases hnew
  | create | copy | mint | transfer | move | delete | spawn | exit | send | sendBlock | recv
    | recvBlock | reply | memCreate | asMap | asUnmap | memSeal | setPrio | threadJoin
    | threadLeave | threadLeaveLeader | maskSet =>
    change has (s.ipc.notif o) i = true at hnew; rw [hold] at hnew; cases hnew

end Formal.Cap
