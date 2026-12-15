/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The abstract specification of the capability calls: `cap_copy`, `cap_mint`,
`cap_move`, `cap_delete`, `cap_revoke`, capability transfer over IPC (a
derived copy into the receiver), object creation, `process_create` and process
exit. `cap_identify` changes no state and is not a step.

The step relation is nondeterministic where the kernel chooses: which free
handle a new capability lands in, which object and pid a creation uses, and
which process receives an IPC transfer. A refinement fixes those choices.

Two behaviours the design does not state are fixed here, because the
properties depend on them:

* `cap_delete` of a slot that has derived children re-links each child to the
  deleted the parent of the slot. Leaving the link
  dangling would let a revoke of the grandparent miss the children, and a later
  capability written into the reused slot would become their parent.
* `cap_move` re-points every child of the moved slot at its new slot, for the
  same reason.

Process exit requires the table to be empty: teardown deletes slot by slot
first, so every child elsewhere is re-linked before the table of its parent goes.
-/

import Formal.Cap.State

namespace Formal.Cap

open St

/-- The child of `x` now hangs off `np`. -/
def reparent (x : Slot) (np : Option Slot) (k : Cap) : Cap :=
  if k.parent = some x then { k with parent := np } else k

/-- A root capability: full rights, no badge, no parent. -/
def Cap.root (o : ObjRef) (kind : Kind) (r : Rights) (born : Nat) : Cap :=
  { obj := o, kind := kind, rights := r, badge := 0, parent := none, born := born }

/-- Wake every thread blocked through a slot `s'` no longer holds: a slot of
    the table the thread acts on. -/
def cancelGone (s' : St) (I : Ipc) : Ipc :=
  { I with th := fun q =>
      match (I.th q).slot with
      | some h => if (s'.lookup ⟨I.space q, h⟩).isSome then I.th q else TState.running
      | none => I.th q }

/-- The kinds `core::quota` counts: endpoints and notifications, which share
    one object pool (`MkObjNew`). -/
def Quota (kind : Kind) : Prop := kind = .endpoint ∨ kind = .notification

instance (kind : Kind) : Decidable (Quota kind) := by unfold Quota; infer_instance

/-- The counts after `c` makes an object of `kind`. -/
def charge (s : St) (c : Pid) (kind : Kind) : Pid → Nat :=
  if Quota kind then setF s.made c (s.made c + 1) else s.made

def createPost (s : St) (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights) (h : Handle) : St :=
  ({ s with created := setF s.created o (some (kind, r)), made := charge s c kind }.put ⟨c, h⟩
      (some (Cap.root o kind r s.clock))).tick

/-- A derived copy of `k` (held at `src`) into `dst` with rights `r` and badge `b`. -/
def derivePost (s : St) (src dst : Slot) (k : Cap) (r : Rights) (b : Badge) : St :=
  (s.put dst (some { k with rights := r, badge := b, parent := some src, born := s.clock })).tick

/-- The IPC state after a step that may empty slots: a thread blocked through
    a slot the step emptied runs again (`cancelGone`). Another thread of the
    the process of the caller may be blocked through the very slot. -/
def cancelled (s s' : St) : St := { s' with ipc := cancelGone s' s.ipc }

@[simp] theorem lookup_cancelled (s s' : St) (x : Slot) : (cancelled s s').lookup x = s'.lookup x := rfl
@[simp] theorem maskOf_cancelled (s s' : St) (p : Pid) : (cancelled s s').maskOf p = s'.maskOf p := rfl
@[simp] theorem procs_cancelled (s s' : St) : (cancelled s s').procs = s'.procs := rfl
@[simp] theorem created_cancelled (s s' : St) : (cancelled s s').created = s'.created := rfl
@[simp] theorem procObj_cancelled (s s' : St) : (cancelled s s').procObj = s'.procObj := rfl
@[simp] theorem clock_cancelled (s s' : St) : (cancelled s s').clock = s'.clock := rfl
@[simp] theorem mem_cancelled (s s' : St) : (cancelled s s').mem = s'.mem := rfl
@[simp] theorem sched_cancelled (s s' : St) : (cancelled s s').sched = s'.sched := rfl
@[simp] theorem ipc_cancelled (s s' : St) : (cancelled s s').ipc = cancelGone s' s.ipc := rfl

/-- `cancelGone` reads the state only through its slots. -/
theorem cancelGone_congr {s1 s2 : St} (I : Ipc) (h : ∀ x, s1.lookup x = s2.lookup x) :
    cancelGone s1 I = cancelGone s2 I := by
  unfold cancelGone; simp only [h]

/-- Cancelling after the clock ticks is cancelling before it. -/
theorem cancelled_tick (s s' : St) : cancelled s s'.tick = (cancelled s s').tick := by
  unfold cancelled
  rw [cancelGone_congr s.ipc (fun x => lookup_tick s' x)]
  rfl

/-- With the slot of no blocked thread emptied, `cancelGone` changes nothing. -/
theorem cancelGone_self {s' : St} {I : Ipc}
    (h : ∀ q x, (I.th q).slot = some x → (s'.lookup ⟨I.space q, x⟩).isSome = true) :
    cancelGone s' I = I := by
  cases I with
  | mk th inbox replyTo notif got space =>
    unfold cancelGone
    simp only [Ipc.mk.injEq, and_true]
    funext q
    cases hs : (th q).slot with
    | none => simp
    | some x => simp [h q x hs]

/-- Two cancels in a row are the later one alone, when every slot the later
    state holds the earlier one held too: a thread the first cancel woke has
    no slot left in the second, and runs either way. -/
theorem cancelGone_twice {A B : St} (I : Ipc)
    (hmono : ∀ x, (B.lookup x).isSome = true → (A.lookup x).isSome = true) :
    cancelGone B (cancelGone A I) = cancelGone B I := by
  cases I with
  | mk th inbox replyTo notif got space =>
    unfold cancelGone
    simp only [Ipc.mk.injEq, and_true, true_and]
    funext q
    cases hs : (th q).slot with
    | none => simp [hs]
    | some x =>
      by_cases ha : (A.lookup ⟨space q, x⟩).isSome = true
      · simp [hs, ha]
      · have hb : (B.lookup ⟨space q, x⟩).isSome = false := by
          cases e : (B.lookup ⟨space q, x⟩).isSome
          · rfl
          · exact absurd (hmono _ e) ha
        simp [hs, ha, hb, TState.slot]

def movePost (s : St) (src dst : Slot) (k : Cap) : St :=
  (cancelled s (((s.mapCaps fun _ c => some (reparent src (some dst) c)).put src none).put dst
    (some k))).tick

def deletePost (s : St) (x : Slot) (k : Cap) : St :=
  (cancelled s ((s.mapCaps fun _ c => some (reparent x k.parent c)).put x none)).tick

def spawnPost (s : St) (c child : Pid) (mask : Caps) (o : ObjRef) (r : Rights) (h : Handle) : St :=
  ({ s with
      procs := setF s.procs child (some { mask := mask, table := fun _ => none })
      created := setF s.created o (some (.process, r))
      procObj := setF s.procObj o (some child)
      sched := { s.sched with maxLvl := setF s.sched.maxLvl child (s.sched.maxLvl c) }
      made := setF s.made child 0 }.put ⟨c, h⟩
      (some (Cap.root o .process r s.clock))).tick

def exitPost (s : St) (p : Pid) : St :=
  { s with
    procs := setF s.procs p none
    procObj := fun o => if s.procObj o = some p then none else s.procObj o
    ipc := { s.ipc with
      th := fun q => if q = p ∨ s.ipc.th q = TState.replyWait p then TState.running else s.ipc.th q
      replyTo := setF s.ipc.replyTo p none }
    made := setF s.made p 0 }

/-- Thread `t` joins process `c`: it acts on `c` table, with IPC state of
    its own, running. -/
def threadJoinPost (s : St) (c t : Pid) : St :=
  { s with ipc := { s.ipc with
      space := setF s.ipc.space t c
      th := setF s.ipc.th t TState.running
      inbox := setF s.ipc.inbox t none
      replyTo := setF s.ipc.replyTo t none
      got := setF s.ipc.got t none } }

/-- Thread `t` ends: it acts on no table again, whatever it was blocked in is
    over, a caller waiting on a reply it owed is released, and a server that
    owed it a reply owes nothing. -/
def threadLeavePost (s : St) (t : Pid) : St :=
  { s with ipc := { s.ipc with
      space := setF s.ipc.space t t
      th := fun q => if q = t ∨ s.ipc.th q = TState.replyWait t then TState.running else s.ipc.th q
      inbox := setF s.ipc.inbox t none
      replyTo := fun q => if q = t ∨ s.ipc.replyTo q = some t then none else s.ipc.replyTo q
      got := setF s.ipc.got t none } }

/-- `thread_set_priority(t, lvl)`: the level of the thread object becomes `l`. -/
def setPrioPost (s : St) (t : ObjRef) (l : Nat) : St :=
  { s with sched := { s.sched with lvl := setF s.sched.lvl t l } }.tick

/-! ### IPC -/

/-- A send meets a receiver blocked on the endpoint: the message and the
    the badge of the sender are delivered; a call leaves the caller waiting for the
    receiver reply and gives the receiver its one-shot reply right. -/
def deliverPost (s : St) (c r : Pid) (b : Badge) (m : List Nat) (call : Bool) : St :=
  { s with ipc := { s.ipc with
      inbox := setF s.ipc.inbox r (some (c, b, m))
      th := setF (setF s.ipc.th r TState.running) c (if call then TState.replyWait r else TState.running)
      replyTo := if call then setF s.ipc.replyTo r (some c) else s.ipc.replyTo } }.tick

def sendBlockPost (s : St) (c : Pid) (e : ObjRef) (h : Handle) (b : Badge) (m : List Nat)
    (call : Bool) : St :=
  { s with ipc := { s.ipc with th := setF s.ipc.th c (TState.sendBlocked e h b m call) } }.tick

/-- A receive takes a sender blocked on the endpoint. -/
def takePost (s : St) (c q : Pid) (b : Badge) (m : List Nat) (call : Bool) : St :=
  { s with ipc := { s.ipc with
      inbox := setF s.ipc.inbox c (some (q, b, m))
      th := setF s.ipc.th q (if call then TState.replyWait c else TState.running)
      replyTo := if call then setF s.ipc.replyTo c (some q) else s.ipc.replyTo } }.tick

def recvBlockPost (s : St) (c : Pid) (e : ObjRef) (h : Handle) : St :=
  { s with ipc := { s.ipc with th := setF s.ipc.th c (TState.recvBlocked e h) } }.tick

/-- `reply`: the reply right is used once. -/
def replyPost (s : St) (c q : Pid) (m : List Nat) : St :=
  { s with ipc := { s.ipc with
      inbox := setF s.ipc.inbox q (some (c, 0, m))
      th := setF s.ipc.th q TState.running
      replyTo := setF s.ipc.replyTo c none } }.tick

def signalPost (s : St) (o : ObjRef) (bits : Nat) : St :=
  { s with ipc := { s.ipc with notif := setF s.ipc.notif o (s.ipc.notif o ||| bits) } }.tick

def waitPost (s : St) (c : Pid) (o : ObjRef) : St :=
  { s with ipc := { s.ipc with
      got := setF s.ipc.got c (some (s.ipc.notif o))
      notif := setF s.ipc.notif o 0 } }.tick

/-! ### Memory objects and address spaces -/

/-- `mem_create`: a new memory object over frames no object owns, and the root
    capability to it in the table of the caller. -/
def memCreatePost (s : St) (c : Pid) (o : ObjRef) (r : Rights) (h : Handle) (fs : List Nat) :
    St :=
  { createPost s c o .memoryObject r h with
    mem := { s.mem with
      frames := setF s.mem.frames o fs
      owner := fun f => if f ∈ fs then some o else s.mem.owner f } }

/-- `as_map`: page `va` of address space `a` maps page `i` of `mo`, frame `f`. -/
def asMapPost (s : St) (a va mo i f : Nat) (w : Bool) : St :=
  { s with mem := { s.mem with
      maps := setF s.mem.maps a (setF (s.mem.maps a) va (some ⟨mo, i, f, w⟩)) } }.tick

def asUnmapPost (s : St) (a va : Nat) : St :=
  { s with mem := { s.mem with
      maps := setF s.mem.maps a (setF (s.mem.maps a) va none) } }.tick

/-- `mem_seal`: the object becomes immutable and every writable mapping of it
    is removed. -/
def sealPost (s : St) (mo : ObjRef) : St :=
  { s with mem := { s.mem with
      sealed := setF s.mem.sealed mo true
      maps := fun a va => match s.mem.maps a va with
        | some e => if e.mo = mo ∧ e.write = true then none else some e
        | none => none } }.tick

/-- The class mask of a process set to `m` (`core::mask::set_mask`), after the
    capabilities of a class `m` leaves out have been deleted one by one, each
    a `delete` step. Nothing else changes: no capability, object or thread. -/
def maskSetPost (s : St) (p : Pid) (m : Caps) : St :=
  { s with procs := fun q => if q = p then (s.procs q).map (fun Q => { Q with mask := m })
      else s.procs q }

theorem lookup_maskSetPost (s : St) (p : Pid) (m : Caps) (x : Slot) :
    (maskSetPost s p m).lookup x = s.lookup x := by
  unfold maskSetPost St.lookup
  by_cases h : x.pid = p
  · subst h; simp only [if_true]; cases s.procs x.pid <;> rfl
  · simp only [if_neg h]

theorem maskOf_maskSetPost (s : St) (p : Pid) (m : Caps) (q : Pid) :
    (maskSetPost s p m).maskOf q = if q = p then (s.maskOf q).map (fun _ => m) else s.maskOf q := by
  unfold maskSetPost St.maskOf
  by_cases h : q = p
  · subst h; simp only [if_true]; cases s.procs q <;> rfl
  · simp only [if_neg h]

@[simp] theorem created_maskSetPost (s : St) (p : Pid) (m : Caps) :
    (maskSetPost s p m).created = s.created := rfl
@[simp] theorem procObj_maskSetPost (s : St) (p : Pid) (m : Caps) :
    (maskSetPost s p m).procObj = s.procObj := rfl
@[simp] theorem clock_maskSetPost (s : St) (p : Pid) (m : Caps) :
    (maskSetPost s p m).clock = s.clock := rfl
@[simp] theorem ipc_maskSetPost (s : St) (p : Pid) (m : Caps) :
    (maskSetPost s p m).ipc = s.ipc := rfl
@[simp] theorem mem_maskSetPost (s : St) (p : Pid) (m : Caps) :
    (maskSetPost s p m).mem = s.mem := rfl
@[simp] theorem sched_maskSetPost (s : St) (p : Pid) (m : Caps) :
    (maskSetPost s p m).sched = s.sched := rfl

/-- `x` is derived from `a`: following parent links from `x` reaches `a`. -/
inductive Desc (s : St) : Slot → Slot → Prop
  | child {x a : Slot} {k : Cap} : s.lookup x = some k → k.parent = some a → Desc s x a
  | trans {x y a : Slot} {k : Cap} : s.lookup x = some k → k.parent = some y → Desc s y a →
      Desc s x a

/-- The outcome of `cap_revoke(a)`: every slot derived from `a` is empty and
    nothing else changed. A relation; `Formal.Cap.Exec.revokeExec` computes
    it. -/
structure RevokePost (s s' : St) (a : Slot) : Prop where
  mask : ∀ p, s'.maskOf p = s.maskOf p
  /-- Nothing appears: a capability in `s'` was in `s`, unchanged. -/
  sub : ∀ x k, s'.lookup x = some k → s.lookup x = some k
  cleared : ∀ x, Desc s x a → s'.lookup x = none
  kept : ∀ x, ¬ Desc s x a → s'.lookup x = s.lookup x
  created : s'.created = s.created
  procObj : s'.procObj = s.procObj
  clock : s'.clock = s.clock + 1
  /-- A thread blocked through a slot the revoke cleared is woken; nothing
      else about IPC changes. -/
  ipc : s'.ipc = cancelGone s' s.ipc
  /-- Revoke changes no mapping. -/
  mem : s'.mem = s.mem
  /-- Nor any scheduling level. -/
  sched : s'.sched = s.sched
  /-- Nor any process count of objects made. -/
  made : s'.made = s.made

/-- `c` is a live process and some running thread acts on its table: the
    caller of a step on `c` table. Threads are named by pids, and `s.ipc.space t` is the table thread
    `t` acts on. -/
def Acts (s : St) (c : Pid) : Prop :=
  s.maskOf c ≠ none ∧ ∃ t, s.ipc.th t = .running ∧ s.ipc.space t = c

/-- `t` is the thread of no process: it acts on the table of its own pid, at which no
    process lives, so it can do nothing until it joins one. -/
def Fresh (s : St) (t : Pid) : Prop := s.ipc.space t = t ∧ s.maskOf t = none

/-- A free, valid slot of a live process whose class mask admits the class. -/
def Lands (P : Plat) (s : St) (dst : Slot) (cls : Nat) : Prop :=
  ∃ m, s.maskOf dst.pid = some m ∧ 0 < dst.handle ∧ dst.handle < P.slots ∧
    s.lookup dst = none ∧ has m cls = true

inductive Step (P : Plat) : St → St → Prop
  /-- Object creation (`mem_create`, `as_create`, `thread_create`, endpoint and
      notification creation, and so on): a new object and the root capability
      to it, full rights, in the table of the caller. -/
  | create (s : St) (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights) (h : Handle) :
      s.created o = none → kind ≠ .process →
      Lands P s ⟨c, h⟩ (P.classOf o kind) →
      Acts s c →
      (Quota kind → ∀ m, s.maskOf c = some m → s.made c < P.limitOf m) →
      Step P s (createPost s c o kind r h)
  /-- `cap_copy(src, rights)`: a derived copy within the table of the caller.
      Capabilities reach another process only by IPC transfer. -/
  | copy (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle) (r : Rights) :
      s.lookup ⟨c, hs⟩ = some k → Within r k.rights →
      Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind) →
      Acts s c →
      Step P s (derivePost s ⟨c, hs⟩ ⟨c, hd⟩ k r k.badge)
  /-- `cap_mint(src, rights, badge)`: only an unbadged endpoint or notification. -/
  | mint (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle) (r : Rights) (b : Badge) :
      s.lookup ⟨c, hs⟩ = some k → Within r k.rights →
      (k.kind = .endpoint ∨ k.kind = .notification) → k.badge = 0 →
      Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind) →
      Acts s c →
      Step P s (derivePost s ⟨c, hs⟩ ⟨c, hd⟩ k r b)
  /-- A send over an endpoint the sender holds with the Send and Grant rights
      carries a capability the sender holds into the table of a receiver
      blocked on that endpoint, derived. This is the only way a capability
      reaches another process. -/
  | transfer (s : St) (c : Pid) (he : Handle) (ke : Cap) (hs : Handle) (k : Cap) (dst : Slot)
      (hr : Handle) :
      s.lookup ⟨c, he⟩ = some ke → ke.kind = .endpoint → has ke.rights P.grantRight = true →
      has ke.rights P.sendRight = true →
      (∃ r, s.ipc.th r = .recvBlocked ke.obj hr ∧ s.ipc.space r = dst.pid) →
      s.lookup ⟨c, hs⟩ = some k →
      Lands P s dst (P.classOf k.obj k.kind) →
      Acts s c →
      Step P s (derivePost s ⟨c, hs⟩ dst k k.rights k.badge)
  /-- `cap_move(src, dst)`: to another slot of the table of the caller. -/
  | move (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle) :
      s.lookup ⟨c, hs⟩ = some k →
      Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind) →
      Acts s c →
      Step P s (movePost s ⟨c, hs⟩ ⟨c, hd⟩ k)
  /-- `cap_delete(h)`. -/
  | delete (s : St) (c : Pid) (h : Handle) (k : Cap) :
      s.lookup ⟨c, h⟩ = some k →
      Acts s c →
      Step P s (deletePost s ⟨c, h⟩ k)
  /-- `cap_revoke(h)`. -/
  | revoke (s s' : St) (c : Pid) (h : Handle) (k : Cap) :
      s.lookup ⟨c, h⟩ = some k → RevokePost s s' ⟨c, h⟩ →
      Acts s c →
      Step P s s'
  /-- `process_create`: the class mask of the child is what was verified, cut by the
      creator mask and the ceiling; the creator gets the root Process
      capability. -/
  | spawn (s : St) (c : Pid) (m : Caps) (child : Pid) (verified : Caps) (o : ObjRef) (r : Rights)
      (h : Handle) :
      s.maskOf c = some m → has m P.spawnClass = true →
      Fresh s child → s.created o = none →
      0 < h → h < P.slots → s.lookup ⟨c, h⟩ = none → has m (P.classOf o .process) = true →
      Acts s c →
      Step P s (spawnPost s c child (verified &&& m &&& P.ceiling) o r h)
  /-- Process exit, once its table is empty and every thread that joined it
      has left: its last thread, the one at its own pid, ends. The clock does
      not move: the kernel `close` advances it once per Delete that empties
      the table, and not again. -/
  | exit (s : St) (p : Pid) :
      s.maskOf p ≠ none → (∀ h, s.lookup ⟨p, h⟩ = none) →
      (s.ipc.th p = .running ∧ ∀ u, s.ipc.space u = p → u = p) →
      Step P s (exitPost s p)
  /-- `thread_create`: a thread no process has joins `c`, at the request of a
      running thread of `c`. One of the two steps that change `space`. -/
  | threadJoin (s : St) (c t : Pid) :
      Acts s c → Fresh s t →
      Step P s (threadJoinPost s c t)
  /-- A thread that joined a process ends. The other step that changes
      `space`; the pid of a process ends with `exit`. -/
  | threadLeave (s : St) (t : Pid) :
      s.ipc.space t ≠ t →
      Step P s (threadLeavePost s t)
  /-- The leader thread of a process ends while other threads still act on its
      table: the table stays live, keyed by the pid of the leader, and the
      the thread state of the leader is reset as for any thread that ends. The kernel
      reads its table entry as no table, the specification as its own pid,
      which is where `threadLeavePost` leaves it. -/
  | threadLeaveLeader (s : St) (t : Pid) :
      s.ipc.space t = t → s.maskOf t ≠ none →
      Step P s (threadLeavePost s t)
  /-- `send` or `call` meeting a receiver blocked on the endpoint. -/
  | send (s : St) (c : Pid) (h : Handle) (k : Cap) (r : Pid) (hr : Handle) (m : List Nat)
      (call : Bool) :
      s.ipc.th c = .running → s.lookup ⟨s.ipc.space c, h⟩ = some k → k.kind = .endpoint →
      has k.rights P.sendRight = true → s.ipc.th r = .recvBlocked k.obj hr →
      Step P s (deliverPost s c r k.badge m call)
  /-- `send` or `call` with no receiver: the sender blocks. -/
  | sendBlock (s : St) (c : Pid) (h : Handle) (k : Cap) (m : List Nat) (call : Bool) :
      s.ipc.th c = .running → s.lookup ⟨s.ipc.space c, h⟩ = some k → k.kind = .endpoint →
      has k.rights P.sendRight = true →
      Step P s (sendBlockPost s c k.obj h k.badge m call)
  /-- `receive` taking a sender blocked on the endpoint. A server that owes a
      reply must give it first. -/
  | recv (s : St) (c : Pid) (h : Handle) (k : Cap) (q : Pid) (hq : Handle) (b : Badge)
      (m : List Nat) (call : Bool) :
      s.ipc.th c = .running → s.lookup ⟨s.ipc.space c, h⟩ = some k → k.kind = .endpoint →
      has k.rights P.recvRight = true → s.ipc.replyTo c = none →
      s.ipc.th q = .sendBlocked k.obj hq b m call →
      Step P s (takePost s c q b m call)
  /-- `receive` with no sender: the receiver blocks. -/
  | recvBlock (s : St) (c : Pid) (h : Handle) (k : Cap) :
      s.ipc.th c = .running → s.lookup ⟨s.ipc.space c, h⟩ = some k → k.kind = .endpoint →
      has k.rights P.recvRight = true → s.ipc.replyTo c = none →
      Step P s (recvBlockPost s c k.obj h)
  /-- `reply`: answer the call this server took. -/
  | reply (s : St) (c q : Pid) (m : List Nat) :
      s.ipc.th c = .running → s.ipc.replyTo c = some q →
      Step P s (replyPost s c q m)
  /-- `notify`: OR the caller bits, and the badge of the capability it
      signals through, into a notification. The badge is what tells one
      signaller from another: a minted notification capability always
      sets its bits. -/
  | signal (s : St) (c : Pid) (h : Handle) (k : Cap) (bits : Nat) :
      s.ipc.th c = .running → s.lookup ⟨s.ipc.space c, h⟩ = some k → k.kind = .notification →
      has k.rights P.signalRight = true →
      Step P s (signalPost s k.obj (bits ||| k.badge))
  /-- `wait`: take and clear the pending bits of a notification. -/
  | wait (s : St) (c : Pid) (h : Handle) (k : Cap) :
      s.ipc.th c = .running → s.lookup ⟨s.ipc.space c, h⟩ = some k → k.kind = .notification →
      has k.rights P.waitRight = true →
      Step P s (waitPost s c k.obj)
  /-- `mem_create`. -/
  | memCreate (s : St) (c : Pid) (o : ObjRef) (r : Rights) (h : Handle) (fs : List Nat) :
      s.created o = none → Lands P s ⟨c, h⟩ (P.classOf o .memoryObject) →
      (∀ f ∈ fs, s.mem.owner f = none) → Acts s c →
      Step P s (memCreatePost s c o r h fs)
  /-- `as_map(as, va, m, offset, pages, perms)`, one page at a time: the caller
      holds the address space with Map and the memory object with Map, and with
      MapWrite for a writable mapping, which a sealed object refuses. -/
  | asMap (s : St) (c : Pid) (ha : Handle) (ka : Cap) (hm : Handle) (km : Cap) (va i f : Nat)
      (w : Bool) :
      Acts s c →
      s.lookup ⟨c, ha⟩ = some ka → ka.kind = .addressSpace → has ka.rights P.asMapRight = true →
      s.lookup ⟨c, hm⟩ = some km → km.kind = .memoryObject → has km.rights P.mapRight = true →
      (w = true → has km.rights P.mapWriteRight = true ∧ s.mem.sealed km.obj = false) →
      (s.mem.frames km.obj)[i]? = some f →
      Step P s (asMapPost s ka.obj va km.obj i f w)
  /-- `as_unmap`. -/
  | asUnmap (s : St) (c : Pid) (ha : Handle) (ka : Cap) (va : Nat) :
      Acts s c →
      s.lookup ⟨c, ha⟩ = some ka → ka.kind = .addressSpace → has ka.rights P.asMapRight = true →
      Step P s (asUnmapPost s ka.obj va)
  /-- `mem_seal`. -/
  | memSeal (s : St) (c : Pid) (hm : Handle) (km : Cap) :
      Acts s c →
      s.lookup ⟨c, hm⟩ = some km → km.kind = .memoryObject → has km.rights P.sealRight = true →
      Step P s (sealPost s km.obj)

  /-- The capability word changes of a process (`caps::apply`, `install_spawn`)
      and the class mask of its table follows it (`core::mask::set_mask`). The new
      mask stays within the ceiling and admits every capability the table
      still holds: a narrowing first deletes the rest, as `delete` steps. -/
  | maskSet (s : St) (p : Pid) (m : Caps) :
      s.maskOf p ≠ none → Within m P.ceiling →
      (∀ h k, s.lookup ⟨p, h⟩ = some k → has m (P.classOf k.obj k.kind) = true) →
      Step P s (maskSetPost s p m)

  /-- `thread_set_priority(t, lvl)`: through a Thread capability with the
      Priority right, and only up to the maximum of the caller. -/
  | setPrio (s : St) (c : Pid) (h : Handle) (k : Cap) (l : Nat) :
      Acts s c →
      s.lookup ⟨c, h⟩ = some k → k.kind = .thread → has k.rights P.prioRight = true →
      l ≤ s.sched.maxLvl c →
      Step P s (setPrioPost s k.obj l)

/-- Boot: init (pid 1) with the ceiling as its mask and an empty table. The
    clock starts at 1, as the kernel clock does (`Held::new`). -/
def init (P : Plat) : St where
  procs := fun p => if p = 1 then some { mask := P.ceiling, table := fun _ => none } else none
  created := fun _ => none
  procObj := fun _ => none
  clock := 1
  ipc := Ipc.empty
  mem := Mem.empty
  sched := { maxLvl := fun p => if p = 1 then P.topLvl else 0, lvl := fun _ => 0 }
  made := fun _ => 0

inductive Reachable (P : Plat) : St → Prop
  | boot : Reachable P (init P)
  | step {s s' : St} : Reachable P s → Step P s s' → Reachable P s'

/-- The invariant every reachable state satisfies. -/
structure Inv (P : Plat) (s : St) : Prop where
  /-- Every class mask is inside the ceiling. -/
  ceil : ∀ p m, s.maskOf p = some m → Within m P.ceiling
  /-- No process holds a capability of a class outside its mask. -/
  cls : ∀ x k, s.lookup x = some k →
    ∃ m, s.maskOf x.pid = some m ∧ has m (P.classOf k.obj k.kind) = true
  /-- Every capability is to an object the kernel created, of that kind, with
      no right it was created without. -/
  origin : ∀ x k, s.lookup x = some k → ∃ r, s.created k.obj = some (k.kind, r) ∧ Within k.rights r
  /-- Every derivation link names a live slot holding the same object with at
      least the rights, made earlier. -/
  link : ∀ x k y, s.lookup x = some k → k.parent = some y →
    ∃ k', s.lookup y = some k' ∧ k'.obj = k.obj ∧ k'.kind = k.kind ∧
      Within k.rights k'.rights ∧ k'.born < k.born
  born : ∀ x k, s.lookup x = some k → k.born < s.clock
  /-- Handle 0 and handles past the table are empty. -/
  valid : ∀ x k, s.lookup x = some k → 0 < x.handle ∧ x.handle < P.slots
  /-- A Process object names a live process and was created as one. -/
  pobj : ∀ o p, s.procObj o = some p → s.maskOf p ≠ none ∧ ∃ r, s.created o = some (.process, r)

end Formal.Cap
