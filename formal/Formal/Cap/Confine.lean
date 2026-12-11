/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Authority confinement (M3), on the specification of the capability core.

`Holds s p o` is the authority graph: process `p` holds some capability to
object `o`. A policy `pas` says which edges are allowed. A policy is closed
under transfer when, for any endpoint two processes are both allowed to hold,
whatever the first may hold the second may too: that is the one way the
specification moves a capability between processes.

- `holds_origin`: after a step, a capability to an object that already
  existed is held by a process that already held that object, or reached it by
  a transfer from a process that held both it and an endpoint the receiver
  also held.
- `authority_confinement`: so if the authority graph is within a transfer-
  closed policy before a step, every edge to an existing object after it is
  within the policy too.

This covers objects that exist before the step. A creating step gives its
caller authority to a fresh object, which no policy fixed in advance can name;
`Label.lean` covers those with a policy over object labels, each new object
labelled by its one holder. It is a theorem about the specification; it
reaches the running kernel through the M2 refinement, which does not exist yet.
-/

import Formal.Cap.Headline
import Formal.Cap.Ipc

namespace Formal.Cap

open St

/-- The authority graph: `p` holds a capability to `o`. -/
def Holds (s : St) (p : Pid) (o : ObjRef) : Prop :=
  ∃ h k, s.lookup ⟨p, h⟩ = some k ∧ k.obj = o

/-- A policy closed under transfer over an endpoint both sides may hold. -/
def TransferClosed (pas : Pid → ObjRef → Prop) : Prop :=
  ∀ c r e o, pas c e → pas r e → pas c o → pas r o

private theorem holds_of (s : St) (x : Slot) (k : Cap) (h : s.lookup x = some k) :
    Holds s x.pid k.obj := ⟨x.handle, k, h, rfl⟩

/-- **Where authority after a step comes from.** -/
theorem holds_origin {P : Plat} {s s' : St} (J : IpcInv P s) (st : Step P s s')
    {x : Slot} {k' : Cap} (hk' : s'.lookup x = some k') (hold : s.created k'.obj ≠ none) :
    Holds s x.pid k'.obj ∨
      ∃ c e, Holds s c e ∧ Holds s x.pid e ∧ Holds s c k'.obj := by
  have same : s.lookup x = some k' → Holds s x.pid k'.obj ∨
      ∃ c e, Holds s c e ∧ Holds s x.pid e ∧ Holds s c k'.obj :=
    fun h => Or.inl (holds_of s x k' h)
  have repar : ∀ (z : Slot) (np : Option Slot) (k1 : Cap), s.lookup x = some k1 →
      k' = reparent z np k1 → Holds s x.pid k'.obj ∨
        ∃ c e, Holds s c e ∧ Holds s x.pid e ∧ Holds s c k'.obj := by
    intro z np k1 h1 he; subst he
    exact Or.inl ⟨x.handle, k1, h1, (reparent_obj _ _ _).symm⟩
  cases st with
  | create c o kind r h ho _ hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_create (by rw [hm]; simp)] at hk'
    split at hk'
    · cases hk'; exact absurd ho hold
    · exact same hk'
  | copy c hs k hd r hk hr hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_derive (by rw [hm]; simp)] at hk'
    split at hk'
    · rename_i hx; subst hx; cases hk'; exact Or.inl ⟨hs, k, hk, rfl⟩
    · exact same hk'
  | mint c hs k hd r b hk hr _ _ hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_derive (by rw [hm]; simp)] at hk'
    split at hk'
    · rename_i hx; subst hx; cases hk'; exact Or.inl ⟨hs, k, hk, rfl⟩
    · exact same hk'
  | transfer c he ke hs k dst hr hke _ _ _ hrb hk hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_derive (by rw [hm]; simp)] at hk'
    split at hk'
    · rename_i hx; subst hx; cases hk'
      obtain ⟨rt, hrt, hrsp⟩ := hrb
      obtain ⟨kr, hkr, hro, -, -⟩ := J.recvAuth _ _ _ hrt
      rw [hrsp] at hkr
      exact Or.inr ⟨c, ke.obj, ⟨he, ke, hke, rfl⟩, ⟨hr, kr, hkr, hro⟩, ⟨hs, k, hk, rfl⟩⟩
    · exact same hk'
  | move c hs k hd hk hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_move (by rw [hm]; simp) (maskOf_of_lookup hk)] at hk'
    split at hk'
    · rename_i hx; subst hx; cases hk'; exact Or.inl ⟨hs, _, hk, rfl⟩
    · split at hk'
      · cases hk'
      · obtain ⟨k1, h1, he⟩ := bind_some_inv hk'; exact repar _ _ k1 h1 he
  | delete c h k hk =>
    rw [lookup_delete (maskOf_of_lookup hk)] at hk'
    split at hk'
    · cases hk'
    · obtain ⟨k1, h1, he⟩ := bind_some_inv hk'; exact repar _ _ k1 h1 he
  | revoke s' c h k _ R => exact same (R.sub x k' hk')
  | spawn c m child verified o r h hm _ hch ho =>
    have hne : c ≠ child := by intro he; subst he; have h2 := hch.2; rw [hm] at h2; cases h2
    rw [lookup_spawn (by rw [hm]; simp) hne] at hk'
    split at hk'
    · cases hk'; exact absurd ho hold
    · split at hk'
      · cases hk'
      · exact same hk'
  | exit p =>
    rw [lookup_exit] at hk'
    split at hk'
    · cases hk'
    · exact same hk'
  | memCreate c o r h fs ho hl =>
    obtain ⟨m, hm, _⟩ := hl
    change (createPost s c o .memoryObject r h).lookup x = _ at hk'
    rw [lookup_create (by rw [hm]; simp)] at hk'
    split at hk'
    · cases hk'; exact absurd ho hold
    · exact same hk'
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio | threadJoin | threadLeave | threadLeaveLeader => exact same hk'
  | maskSet q m0 => rw [lookup_maskSetPost] at hk'; exact same hk'

/-- **Authority confinement.** If every edge of the authority graph is within
    a transfer-closed policy before a step, every edge to an object that
    existed before it is within the policy after it. -/
theorem authority_confinement {P : Plat} {s s' : St} (pas : Pid → ObjRef → Prop)
    (hcl : TransferClosed pas) (hin : ∀ p o, Holds s p o → pas p o)
    (J : IpcInv P s) (st : Step P s s') {p : Pid} {o : ObjRef}
    (hold : s.created o ≠ none) (h : Holds s' p o) : pas p o := by
  obtain ⟨hh, k', hk', ho⟩ := h
  subst ho
  rcases holds_origin J st hk' hold with h1 | ⟨c, e, hce, hpe, hco⟩
  · exact hin _ _ h1
  · exact hcl c p e k'.obj (hin _ _ hce) (hin _ _ hpe) (hin _ _ hco)

/-- Along any run from a reachable state, the same holds at every step. -/
theorem authority_confinement_reachable {P : Plat} {s s' : St} (hr : Reachable P s)
    (pas : Pid → ObjRef → Prop) (hcl : TransferClosed pas) (hin : ∀ p o, Holds s p o → pas p o)
    (st : Step P s s') {p : Pid} {o : ObjRef} (hold : s.created o ≠ none)
    (h : Holds s' p o) : pas p o :=
  authority_confinement pas hcl hin (ipcinv_reachable hr) st hold h

end Formal.Cap
