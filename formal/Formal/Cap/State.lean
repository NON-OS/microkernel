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
/-- An index into the table of a process. Handle 0 is never valid. -/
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

/-- One capability (`Cap` in the design). `born` is ghost: the kernel step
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
  /-- The Grant right on an endpoint capability: a send through it may carry
      a capability into the table of the receiver. -/
  grantRight : Nat
  /-- Slots per table (4096). -/
  slots : Nat
  /-- The endpoint rights `Send` and `Receive`, and the notification rights
      `Signal` and `Wait`, as bit indices in the rights of a capability. -/
  sendRight : Nat
  recvRight : Nat
  signalRight : Nat
  waitRight : Nat
  /-- MemoryObject rights `Map`, `MapWrite` and `Seal`, and the AddressSpace
      right `Map`, as bit indices. -/
  mapRight : Nat
  mapWriteRight : Nat
  sealRight : Nat
  asMapRight : Nat
  /-- The Thread right `Priority`, as a bit index: `thread_set_priority`
      through a Thread capability needs it. -/
  prioRight : Nat
  /-- The most urgent scheduling level, the maximum of the init. The kernel has five
      bands (`process/scheduler/selection/band_scan.rs`), so this is 4. -/
  topLvl : Nat
  /-- How many live objects a process with a class mask may have made
      (`core::quota::limit_for`: 1024 with RegisterService, else 64). -/
  limitOf : Caps → Nat

/-- What the thread of a process is doing, as far as IPC is concerned. A blocked
    thread records the slot whose capability it blocked on, so a revoke that
    clears that slot can cancel it. -/
inductive TState where
  | running
  /-- Blocked in `send` or `call` on endpoint `ep` through its slot `h`. -/
  | sendBlocked (ep : ObjRef) (h : Handle) (badge : Badge) (msg : List Nat) (call : Bool)
  /-- Blocked in `receive` on endpoint `ep` through its slot `h`. -/
  | recvBlocked (ep : ObjRef) (h : Handle)
  /-- Made a call that `server` took, and waits for its reply. -/
  | replyWait (server : Pid)
  deriving DecidableEq, Repr

/-- The handle a blocked thread waits through, if any. -/
def TState.slot : TState → Option Handle
  | .sendBlocked _ h _ _ _ => some h
  | .recvBlocked _ h => some h
  | _ => none

structure Ipc where
  th : Pid → TState
  /-- The last message a process received: ghost sender pid, badge, payload.
      The kernel hands the receiver only the badge and payload. -/
  inbox : Pid → Option (Pid × Badge × List Nat)
  /-- The one-shot reply right a server holds for the call it took. -/
  replyTo : Pid → Option Pid
  /-- Each notification object word of pending bits. -/
  notif : ObjRef → Nat
  /-- The bits the last `wait` took of a process. -/
  got : Pid → Option Nat
  /-- The table a thread acts on: a thread is named by a pid, and acts on
      the table of the process it belongs to. The first thread of a process acts
      on its own table. -/
  space : Pid → Pid

def Ipc.empty : Ipc where
  th := fun _ => .running
  inbox := fun _ => none
  replyTo := fun _ => none
  notif := fun _ => 0
  got := fun _ => none
  space := fun p => p

/-- One page mapping in an address space: page `page` of memory object `mo`,
    which is physical frame `frame`, mapped writable or not. -/
structure MapEnt where
  mo : ObjRef
  page : Nat
  frame : Nat
  write : Bool
  deriving DecidableEq, Repr

/-- Memory objects and address spaces (`07-target-object-model.md`, Memory). -/
structure Mem where
  /-- The frames of each memory object, in page order. -/
  frames : ObjRef → List Nat
  /-- Which memory object a physical frame belongs to. -/
  owner : Nat → Option ObjRef
  /-- `mem_seal` has made the object immutable. -/
  sealed : ObjRef → Bool
  /-- The mappings of each address space, by virtual page. -/
  maps : ObjRef → Nat → Option MapEnt

def Mem.empty : Mem where
  frames := fun _ => []
  owner := fun _ => none
  sealed := fun _ => false
  maps := fun _ _ => none

/-- The scheduler part of the state. The kernel runs five fixed bands with
    round robin inside a band; a level here is the urgency of a band, `4 - band`
    in `band_scan.rs` numbering, so a larger level runs first. -/
structure Sched where
  /-- The most urgent level a process may give a thread, fixed when it is
      created (`07-target-object-model.md`, Scheduling). -/
  maxLvl : Pid → Nat
  /-- The level of each thread object. -/
  lvl : ObjRef → Nat

structure St where
  procs : Pid → Option Proc
  /-- Ghost: the kind and the full rights every object was created with. -/
  created : ObjRef → Option (Kind × Rights)
  /-- Which live process a Process object names. -/
  procObj : ObjRef → Option Pid
  /-- Ghost step counter, the source of `Cap.born`. -/
  clock : Nat
  ipc : Ipc
  mem : Mem
  sched : Sched
  /-- Live objects each process made (`core::quota` count). Nothing in
      the model frees an object, so it only grows until the pid is reused. -/
  made : Pid → Nat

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
    simp only [h, Option.map, Option.bind]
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
@[simp] theorem ipc_tick (s : St) : s.tick.ipc = s.ipc := rfl
@[simp] theorem mem_tick (s : St) : s.tick.mem = s.mem := rfl
@[simp] theorem ipc_put (s : St) (x : Slot) (v : Option Cap) : (s.put x v).ipc = s.ipc := rfl
@[simp] theorem ipc_mapCaps (s : St) (f : Slot → Cap → Option Cap) :
    (s.mapCaps f).ipc = s.ipc := rfl
@[simp] theorem created_mapCaps (s : St) (f : Slot → Cap → Option Cap) :
    (s.mapCaps f).created = s.created := rfl
@[simp] theorem procObj_mapCaps (s : St) (f : Slot → Cap → Option Cap) :
    (s.mapCaps f).procObj = s.procObj := rfl
@[simp] theorem clock_mapCaps (s : St) (f : Slot → Cap → Option Cap) :
    (s.mapCaps f).clock = s.clock := rfl

end St

end Formal.Cap
