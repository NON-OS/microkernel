/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The state of the target capability core: one flat capability table per
process, each slot holding a capability to one kernel object with rights, a
badge and the slot it was derived from; a class mask per process fixed at
creation; and the ghost record of every object the kernel has created.

This is the abstract specification of the object model in the TCB review
(`docs/architecture/07-target-object-model.md` and
`08-target-syscall-surface.md` on the staging repository). The kernel that
runs today has no object capabilities: its capability is a bit in a 44-bit
word per process, which the whole-system model in `Formal.State` describes.
Nothing here is bound to running code yet. The binding is the refinement
milestone that follows, once phase 3 of the migration lands the capability
table in Rust.
-/

import Formal.Bits

namespace Formal.Cap

abbrev Pid := Nat
/-- An index into a process's table. Handle 0 is never valid. -/
abbrev Handle := Nat
/-- A kernel object. Never visible to userland; the table holds it. -/
abbrev ObjRef := Nat
/-- A rights mask; its meaning depends on the kind. `Within a b` is `a ⊆ b`. -/
abbrev Rights := Nat
abbrev Badge := Nat

inductive Kind where
  | process | addressSpace | thread | endpoint | notification | memoryObject
  | irqHandler | iommuDomain | device | portRange | quota | verdict
  deriving DecidableEq, Repr

/-- A slot: a process and an index into its table (`SlotRef`). -/
structure Slot where
  pid : Pid
  handle : Handle
  deriving DecidableEq, Repr

/-- One capability (`Cap` in the design). `born` is ghost: the kernel's step
    count when the slot was filled by derivation or creation. It is what makes
    the derivation links a forest: a parent is always older than its child. -/
structure Cap where
  obj : ObjRef
  kind : Kind
  rights : Rights
  badge : Badge
  parent : Option Slot
  born : Nat
  deriving DecidableEq, Repr

structure Proc where
  /-- The class mask, fixed at creation. -/
  mask : Caps
  table : Handle → Option Cap

/-- What the theorems hold for every value of. -/
structure Plat where
  /-- `CEILING`, baked into the kernel image. -/
  ceiling : Caps
  /-- The capability class of an object of a kind (`abi/caps.toml`). For an
      endpoint it is the class the endpoint was registered under. -/
  classOf : ObjRef → Kind → Nat
  /-- The class a process needs to create a child (SpawnBroker, bit 23). -/
  spawnClass : Nat
  /-- The right on a Process capability that lets its holder copy into that
      process's table. -/
  grantRight : Nat
  /-- Slots per table (4096). -/
  slots : Nat

structure St where
  procs : Pid → Option Proc
  /-- Ghost: the kind and the full rights every object was created with. -/
  created : ObjRef → Option (Kind × Rights)
  /-- Which live process a Process object names. -/
  procObj : ObjRef → Option Pid
  /-- Ghost step counter, the source of `Cap.born`. -/
  clock : Nat

/-- Point update of a function. -/
def setF {α β : Type} [DecidableEq α] (f : α → β) (a : α) (b : β) : α → β :=
  fun x => if x = a then b else f x

@[simp] theorem setF_same {α β : Type} [DecidableEq α] (f : α → β) (a : α) (b : β) :
    setF f a b a = b := by simp [setF]

theorem setF_apply {α β : Type} [DecidableEq α] (f : α → β) (a : α) (b : β) (x : α) :
    setF f a b x = if x = a then b else f x := rfl

namespace St

def lookup (s : St) (x : Slot) : Option Cap := (s.procs x.pid).bind (·.table x.handle)

/-- The class mask of a live process. -/
def maskOf (s : St) (p : Pid) : Option Caps := (s.procs p).map (·.mask)

theorem maskOf_of_lookup {s : St} {x : Slot} {k : Cap} (h : s.lookup x = some k) :
    s.maskOf x.pid ≠ none := by
  unfold lookup at h; unfold maskOf
  cases hp : s.procs x.pid with
  | none => rw [hp] at h; cases h
  | some Q => simp

/-- Write one slot. Writing into a pid with no process changes nothing. -/
def put (s : St) (x : Slot) (v : Option Cap) : St :=
  { s with procs := fun p => (s.procs p).map fun Q =>
      { Q with table := fun h => if p = x.pid ∧ h = x.handle then v else Q.table h } }

/-- Rewrite or clear every occupied slot. -/
def mapCaps (s : St) (f : Slot → Cap → Option Cap) : St :=
  { s with procs := fun p => (s.procs p).map fun Q =>
      { Q with table := fun h => (Q.table h).bind (f ⟨p, h⟩) } }

def tick (s : St) : St := { s with clock := s.clock + 1 }

theorem lookup_put_same (s : St) (x : Slot) (v : Option Cap) (hx : s.maskOf x.pid ≠ none) :
    (s.put x v).lookup x = v := by
  unfold lookup put
  cases h : s.procs x.pid with
  | none => simp [maskOf, h] at hx
  | some Q => simp [h]

theorem lookup_put_other (s : St) (x y : Slot) (v : Option Cap) (hy : y ≠ x) :
    (s.put x v).lookup y = s.lookup y := by
  unfold lookup put
  cases h : s.procs y.pid with
  | none => simp [h]
  | some Q =>
    simp only [h, Option.map_some', Option.some_bind]
    have : ¬ (y.pid = x.pid ∧ y.handle = x.handle) := by
      intro ⟨a, b⟩
      apply hy
      cases x; cases y; simp_all
    simp [this]

theorem lookup_put (s : St) (x y : Slot) (v : Option Cap) (hx : s.maskOf x.pid ≠ none) :
    (s.put x v).lookup y = if y = x then v else s.lookup y := by
  by_cases h : y = x
  · subst h; simp [lookup_put_same s y v hx]
  · simp [h, lookup_put_other s x y v h]

theorem procs_put_isSome (s : St) (x : Slot) (v : Option Cap) (p : Pid) :
    ((s.put x v).procs p).isSome = (s.procs p).isSome := by
  unfold put; cases h : s.procs p <;> simp [h]

theorem maskOf_put (s : St) (x : Slot) (v : Option Cap) (p : Pid) :
    (s.put x v).maskOf p = s.maskOf p := by
  unfold maskOf
  unfold put; cases h : s.procs p <;> simp [h]

theorem lookup_mapCaps (s : St) (f : Slot → Cap → Option Cap) (x : Slot) :
    (s.mapCaps f).lookup x = (s.lookup x).bind (f x) := by
  unfold lookup mapCaps
  cases h : s.procs x.pid with
  | none => simp [h]
  | some Q => simp [h]

theorem procs_mapCaps_isSome (s : St) (f : Slot → Cap → Option Cap) (p : Pid) :
    ((s.mapCaps f).procs p).isSome = (s.procs p).isSome := by
  unfold mapCaps; cases h : s.procs p <;> simp [h]

theorem maskOf_mapCaps (s : St) (f : Slot → Cap → Option Cap) (p : Pid) :
    (s.mapCaps f).maskOf p = s.maskOf p := by
  unfold maskOf
  unfold mapCaps; cases h : s.procs p <;> simp [h]

@[simp] theorem lookup_tick (s : St) (x : Slot) : s.tick.lookup x = s.lookup x := rfl
@[simp] theorem maskOf_tick (s : St) (p : Pid) : s.tick.maskOf p = s.maskOf p := rfl
@[simp] theorem procs_tick (s : St) : s.tick.procs = s.procs := rfl
@[simp] theorem clock_tick (s : St) : s.tick.clock = s.clock + 1 := rfl
@[simp] theorem created_tick (s : St) : s.tick.created = s.created := rfl
@[simp] theorem procObj_tick (s : St) : s.tick.procObj = s.procObj := rfl
@[simp] theorem created_put (s : St) (x : Slot) (v : Option Cap) :
    (s.put x v).created = s.created := rfl
@[simp] theorem procObj_put (s : St) (x : Slot) (v : Option Cap) :
    (s.put x v).procObj = s.procObj := rfl
@[simp] theorem clock_put (s : St) (x : Slot) (v : Option Cap) :
    (s.put x v).clock = s.clock := rfl
@[simp] theorem created_mapCaps (s : St) (f : Slot → Cap → Option Cap) :
    (s.mapCaps f).created = s.created := rfl
@[simp] theorem procObj_mapCaps (s : St) (f : Slot → Cap → Option Cap) :
    (s.mapCaps f).procObj = s.procObj := rfl
@[simp] theorem clock_mapCaps (s : St) (f : Slot → Cap → Option Cap) :
    (s.mapCaps f).clock = s.clock := rfl

end St

end Formal.Cap
