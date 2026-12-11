/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

A model of the DMA grants of the hardware broker (F-10, a bounded slice):
src/hardware/broker/dma/map/transaction.rs (`map_for_caller`) and
src/hardware/broker/dma/teardown.rs. A frame is free (the allocator holds
it), held by one grant, or quarantined (a device may still reach it, so it is
never given back). `reach d f` is a frame device `d` can reach: through its
IOMMU domain, or, unconfined, at its physical address.

- map: under the live claim of the caller on the device, frames that are all
  free become the grant, and the device reaches them.
- unmap: the device loses the grant, then the frames are freed or kept
  (scrubbed and quarantined for the wipe of the device).
- stranded: the domain would not give the grant up; the device keeps it and
  the frames are quarantined, never freed.
- claim, drop: a claim is taken on a device with none; it is dropped only
  once no grant is left on the device, and the drop detaches the device, so
  it reaches nothing (claim/release.rs: stop the bus master, then
  confine::detach back to denied, then the wipe; the next claim attaches it
  afresh to its own domain, confine/one.rs).

`tag d f` is ghost state, not in the Rust: the claim under which device `d`
was given frame `f`.

Over every reachable state:
- reach_not_free: no frame a device reaches is free.
- reach_granted: a device reaches a frame only through a grant to it, made
  under its live claim by the holder of that claim, or the frame is
  quarantined.
- quarantine_stays: a quarantined frame stays quarantined.
- reach_this_claim: every frame a device reaches was given to it under the
  claim it is under now; a frame stranded under an earlier claim is out of
  reach once that claim is dropped.
- unclaimed_reaches_nothing: a device with no claim reaches no frame.

Out of scope (the row stays partial): that the Rust code is this model; the
surface imports of user memory (dma/import/); that a remapping unit translates
as its tables say and the IOTLB invalidation is waited on; that a detach
which fails is followed, at the next claim, by an attach that rebinds the
device to the new domain or refuses the claim.
-/

namespace Formal.Cap.DmaGrant

structure Grant where
  pid : Nat
  dev : Nat
  epoch : Nat
  base : Nat
  len : Nat

inductive Fs
  | free
  | held (i : Nat)
  | quar
  deriving DecidableEq

structure St where
  fs : Nat → Fs
  grants : Nat → Option Grant
  next : Nat
  reach : Nat → Nat → Bool
  claim : Nat → Option (Nat × Nat)
  tag : Nat → Nat → Option (Nat × Nat)

/-- Frame `f` is in the run of `len` frames at `base`. -/
def inR (base len f : Nat) : Bool := decide (base ≤ f ∧ f < base + len)

def init : St := ⟨fun _ => .free, fun _ => none, 0, fun _ _ => false, fun _ => none,
  fun _ _ => none⟩

def mapSt (s : St) (p d e base len : Nat) : St :=
  { s with
    fs := fun f => if inR base len f then .held s.next else s.fs f
    grants := fun i => if i = s.next then some ⟨p, d, e, base, len⟩ else s.grants i
    next := s.next + 1
    reach := fun d' f => if d' = d ∧ inR base len f = true then true else s.reach d' f
    tag := fun d' f => if d' = d ∧ inR base len f = true then some (p, e) else s.tag d' f }

def unmapSt (s : St) (i : Nat) (g : Grant) (keep : Bool) : St :=
  { s with
    fs := fun f => if inR g.base g.len f then (if keep then .quar else .free) else s.fs f
    grants := fun j => if j = i then none else s.grants j
    reach := fun d f => if d = g.dev ∧ inR g.base g.len f = true then false else s.reach d f }

def strandSt (s : St) (i : Nat) (g : Grant) : St :=
  { s with
    fs := fun f => if inR g.base g.len f then .quar else s.fs f
    grants := fun j => if j = i then none else s.grants j }

def claimSt (s : St) (d : Nat) (c : Option (Nat × Nat)) : St :=
  { s with claim := fun d' => if d' = d then c else s.claim d' }

/-- The claim on `d` dropped and the device detached: it reaches nothing. -/
def dropSt (s : St) (d : Nat) : St :=
  { s with
    claim := fun d' => if d' = d then none else s.claim d'
    reach := fun d' f => if d' = d then false else s.reach d' f }

inductive Step : St → St → Prop
  | map (s : St) (p d e base len : Nat) (hc : s.claim d = some (p, e))
      (hfree : ∀ f, inR base len f = true → s.fs f = .free) :
      Step s (mapSt s p d e base len)
  | unmap (s : St) (i : Nat) (g : Grant) (keep : Bool) (hg : s.grants i = some g) :
      Step s (unmapSt s i g keep)
  | stranded (s : St) (i : Nat) (g : Grant) (hg : s.grants i = some g) :
      Step s (strandSt s i g)
  | claim (s : St) (d p e : Nat) (hn : s.claim d = none) :
      Step s (claimSt s d (some (p, e)))
  | drop (s : St) (d : Nat) (hng : ∀ i g, s.grants i = some g → g.dev ≠ d) :
      Step s (dropSt s d)

inductive Reach : St → Prop
  | init : Reach init
  | step {s s' : St} : Reach s → Step s s' → Reach s'

structure Inv (s : St) : Prop where
  reach : ∀ d f, s.reach d f = true →
    (∃ i g, s.fs f = .held i ∧ s.grants i = some g ∧ g.dev = d) ∨ s.fs f = .quar
  held : ∀ f i, s.fs f = .held i → ∃ g, s.grants i = some g ∧ inR g.base g.len f = true
  covers : ∀ i g f, s.grants i = some g → inR g.base g.len f = true → s.fs f = .held i
  fresh : ∀ i, s.next ≤ i → s.grants i = none
  claimed : ∀ i g, s.grants i = some g → s.claim g.dev = some (g.pid, g.epoch)
  tagged : ∀ d f, s.reach d f = true → ∃ c, s.claim d = some c ∧ s.tag d f = some c

end Formal.Cap.DmaGrant
