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
  deleted slot's own parent, as seL4's mapping database does. Leaving the link
  dangling would let a revoke of the grandparent miss the children, and a later
  capability written into the reused slot would become their parent.
* `cap_move` re-points every child of the moved slot at its new slot, for the
  same reason.

Process exit requires the table to be empty: teardown deletes slot by slot
first, so every child elsewhere is re-linked before its parent's table goes.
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

def createPost (s : St) (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights) (h : Handle) : St :=
  ({ s with created := setF s.created o (some (kind, r)) }.put ⟨c, h⟩
      (some (Cap.root o kind r s.clock))).tick

/-- A derived copy of `k` (held at `src`) into `dst` with rights `r` and badge `b`. -/
def derivePost (s : St) (src dst : Slot) (k : Cap) (r : Rights) (b : Badge) : St :=
  (s.put dst (some { k with rights := r, badge := b, parent := some src, born := s.clock })).tick

def movePost (s : St) (src dst : Slot) (k : Cap) : St :=
  (((s.mapCaps fun _ c => some (reparent src (some dst) c)).put src none).put dst (some k)).tick

def deletePost (s : St) (x : Slot) (k : Cap) : St :=
  ((s.mapCaps fun _ c => some (reparent x k.parent c)).put x none).tick

def spawnPost (s : St) (c child : Pid) (mask : Caps) (o : ObjRef) (r : Rights) (h : Handle) : St :=
  ({ s with
      procs := setF s.procs child (some { mask := mask, table := fun _ => none })
      created := setF s.created o (some (.process, r))
      procObj := setF s.procObj o (some child) }.put ⟨c, h⟩
      (some (Cap.root o .process r s.clock))).tick

def exitPost (s : St) (p : Pid) : St :=
  { s with
    procs := setF s.procs p none
    procObj := fun o => if s.procObj o = some p then none else s.procObj o }.tick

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

/-- The caller may write into `p`'s table: it is `p`, or it holds a Process
    capability to `p` with the grant right. -/
def MayWrite (P : Plat) (s : St) (c : Pid) (p : Pid) : Prop :=
  p = c ∨ ∃ hp kp, s.lookup ⟨c, hp⟩ = some kp ∧ kp.kind = .process ∧ s.procObj kp.obj = some p ∧
    has kp.rights P.grantRight = true

/-- A free, valid slot of a live process whose class mask admits the class. -/
def Lands (P : Plat) (s : St) (dst : Slot) (cls : Nat) : Prop :=
  ∃ m, s.maskOf dst.pid = some m ∧ 0 < dst.handle ∧ dst.handle < P.slots ∧
    s.lookup dst = none ∧ has m cls = true

inductive Step (P : Plat) : St → St → Prop
  /-- Object creation (`mem_create`, `as_create`, `thread_create`, endpoint and
      notification creation, and so on): a new object and the root capability
      to it, full rights, in the caller's table. -/
  | create (s : St) (c : Pid) (o : ObjRef) (kind : Kind) (r : Rights) (h : Handle) :
      s.created o = none → kind ≠ .process →
      Lands P s ⟨c, h⟩ (P.classOf o kind) →
      Step P s (createPost s c o kind r h)
  /-- `cap_copy(src, dst_proc, rights)`. -/
  | copy (s : St) (c : Pid) (hs : Handle) (k : Cap) (dst : Slot) (r : Rights) :
      s.lookup ⟨c, hs⟩ = some k → Within r k.rights →
      MayWrite P s c dst.pid → Lands P s dst (P.classOf k.obj k.kind) →
      Step P s (derivePost s ⟨c, hs⟩ dst k r k.badge)
  /-- `cap_mint(src, rights, badge)`: only an unbadged endpoint or notification. -/
  | mint (s : St) (c : Pid) (hs : Handle) (k : Cap) (hd : Handle) (r : Rights) (b : Badge) :
      s.lookup ⟨c, hs⟩ = some k → Within r k.rights →
      (k.kind = .endpoint ∨ k.kind = .notification) → k.badge = 0 →
      Lands P s ⟨c, hd⟩ (P.classOf k.obj k.kind) →
      Step P s (derivePost s ⟨c, hs⟩ ⟨c, hd⟩ k r b)
  /-- A send over an endpoint the sender holds with the grant right carries a
      capability the sender holds into the receiver's table, derived. -/
  | transfer (s : St) (c : Pid) (he : Handle) (ke : Cap) (hs : Handle) (k : Cap) (dst : Slot) :
      s.lookup ⟨c, he⟩ = some ke → ke.kind = .endpoint → has ke.rights P.grantRight = true →
      s.lookup ⟨c, hs⟩ = some k →
      Lands P s dst (P.classOf k.obj k.kind) →
      Step P s (derivePost s ⟨c, hs⟩ dst k k.rights k.badge)
  /-- `cap_move(src, dst_proc)`. -/
  | move (s : St) (c : Pid) (hs : Handle) (k : Cap) (dst : Slot) :
      s.lookup ⟨c, hs⟩ = some k →
      MayWrite P s c dst.pid → Lands P s dst (P.classOf k.obj k.kind) →
      Step P s (movePost s ⟨c, hs⟩ dst k)
  /-- `cap_delete(h)`. -/
  | delete (s : St) (c : Pid) (h : Handle) (k : Cap) :
      s.lookup ⟨c, h⟩ = some k →
      Step P s (deletePost s ⟨c, h⟩ k)
  /-- `cap_revoke(h)`. -/
  | revoke (s s' : St) (c : Pid) (h : Handle) (k : Cap) :
      s.lookup ⟨c, h⟩ = some k → RevokePost s s' ⟨c, h⟩ →
      Step P s s'
  /-- `process_create`: the child's class mask is what was verified, cut by the
      creator's mask and the ceiling; the creator gets the root Process
      capability. -/
  | spawn (s : St) (c : Pid) (m : Caps) (child : Pid) (verified : Caps) (o : ObjRef) (r : Rights)
      (h : Handle) :
      s.maskOf c = some m → has m P.spawnClass = true →
      s.maskOf child = none → s.created o = none →
      0 < h → h < P.slots → s.lookup ⟨c, h⟩ = none → has m (P.classOf o .process) = true →
      Step P s (spawnPost s c child (verified &&& m &&& P.ceiling) o r h)
  /-- Process exit, once its table is empty. -/
  | exit (s : St) (p : Pid) :
      s.maskOf p ≠ none → (∀ h, s.lookup ⟨p, h⟩ = none) →
      Step P s (exitPost s p)

/-- Boot: init (pid 1) with the ceiling as its mask and an empty table. -/
def init (P : Plat) : St where
  procs := fun p => if p = 1 then some { mask := P.ceiling, table := fun _ => none } else none
  created := fun _ => none
  procObj := fun _ => none
  clock := 0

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
