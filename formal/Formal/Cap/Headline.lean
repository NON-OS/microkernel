/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The properties of the target capability core, over every reachable state and
for every platform (ceiling, class assignment, table size). These are the
first three rows of "What a smaller kernel lets the project prove" in
`docs/architecture/13-migration-plan.md`: capability integrity, the ceiling,
and revocation completeness, plus the facts a refinement will need about
derivation, authority and process names.

They are properties of the specification. They say nothing about the kernel
until the refinement from the Rust capability table to `Step` is proved.
-/

import Formal.Cap.Exec

namespace Formal.Cap

open St

/-! ### Capability integrity -/

/-- **Capability integrity.** Every capability in every table is to an object
    the kernel created, of the kind it was created as, with no right it was
    created without; and if it was derived, the slot it was derived from holds
    a capability to the same object with at least its rights. -/
theorem capability_integrity {P : Plat} {s : St} (hr : Reachable P s) {x : Slot} {k : Cap}
    (hk : s.lookup x = some k) :
    (∃ r, s.created k.obj = some (k.kind, r) ∧ Within k.rights r) ∧
    (∀ y, k.parent = some y → ∃ k', s.lookup y = some k' ∧ k'.obj = k.obj ∧ k'.kind = k.kind ∧
      Within k.rights k'.rights) := by
  have I := inv_reachable hr
  refine ⟨I.origin x k hk, fun y hp => ?_⟩
  obtain ⟨k', h1, h2, h3, h4, _⟩ := I.link x k y hk hp
  exact ⟨k', h1, h2, h3, h4⟩

/-- A derived capability never exceeds any ancestor: same object, rights
    inside those of the ancestor. -/
theorem derived_within_ancestor {P : Plat} {s : St} (I : Inv P s) {x a : Slot} (hd : Desc s x a) :
    ∀ kx, s.lookup x = some kx → ∃ ka, s.lookup a = some ka ∧ ka.obj = kx.obj ∧
      ka.kind = kx.kind ∧ Within kx.rights ka.rights ∧ ka.born < kx.born := by
  induction hd with
  | child hk hp =>
    intro kx hkx; rw [hk] at hkx; cases hkx
    exact I.link _ _ _ hk hp
  | trans hk hp _ ih =>
    intro kx hkx; rw [hk] at hkx; cases hkx
    obtain ⟨ky, hky, o1, k1, w1, b1⟩ := I.link _ _ _ hk hp
    obtain ⟨ka, hka, o2, k2, w2, b2⟩ := ih ky hky
    exact ⟨ka, hka, o2.trans o1, k2.trans k1, within_trans w1 w2, by omega⟩

/-- The derivation links form a forest: no slot is derived from itself. -/
theorem derivation_acyclic {P : Plat} {s : St} (hr : Reachable P s) (x : Slot) : ¬ Desc s x x := by
  intro hd
  have I := inv_reachable hr
  obtain ⟨k, hk⟩ := desc_occupied hd
  obtain ⟨ka, hka, _, _, _, hb⟩ := derived_within_ancestor I hd k hk
  rw [hk] at hka; cases hka; omega

/-! ### The ceiling -/

/-- **The ceiling.** the class mask of every process is inside the ceiling, and no
    process holds a capability whose class is outside its mask, hence none
    outside the ceiling. -/
theorem ceiling_respected {P : Plat} {s : St} (hr : Reachable P s) {p : Pid} {m : Caps}
    (hm : s.maskOf p = some m) :
    Within m P.ceiling ∧ ∀ h k, s.lookup ⟨p, h⟩ = some k →
      has m (P.classOf k.obj k.kind) = true ∧ has P.ceiling (P.classOf k.obj k.kind) = true := by
  have I := inv_reachable hr
  refine ⟨I.ceil p m hm, fun h k hk => ?_⟩
  obtain ⟨m', hm', hc⟩ := I.cls ⟨p, h⟩ k hk
  rw [hm] at hm'; cases hm'
  exact ⟨hc, has_of_within (I.ceil p m hm) hc⟩

/-- **A class mask changes only by a mask set, within the ceiling.** A step
    leaves the mask of every live process as it was, ends the process, or is the
    mask-set step (`core::mask::set_mask`, following a change of the
    process capability word): that step gives a mask inside the ceiling
    that admits every capability the table holds, and changes nothing else. -/
theorem class_mask_fixed {P : Plat} {s s' : St} (st : Step P s s') {p : Pid} {m : Caps}
    (hm : s.maskOf p = some m) :
    s'.maskOf p = some m ∨ s'.maskOf p = none ∨
      ∃ m', s' = maskSetPost s p m' ∧ s'.maskOf p = some m' ∧ Within m' P.ceiling ∧
        ∀ h k, s'.lookup ⟨p, h⟩ = some k → has m' (P.classOf k.obj k.kind) = true := by
  cases st with
  | create c o kind r h => left; rw [maskOf_create]; exact hm
  | copy c hs k hd r => left; rw [maskOf_derive]; exact hm
  | mint c hs k hd r b => left; rw [maskOf_derive]; exact hm
  | transfer c he ke hs k dst => left; rw [maskOf_derive]; exact hm
  | move c hs k hd => left; rw [maskOf_move]; exact hm
  | delete c h k => left; rw [maskOf_delete]; exact hm
  | revoke s' c h k _ R => left; rw [R.mask]; exact hm
  | spawn c m0 child verified o r h _ _ hch =>
    left
    have : p ≠ child := by intro he; subst he; have h2 := hch.2; rw [hm] at h2; cases h2
    rw [maskOf_spawn, if_neg this]; exact hm
  | exit q =>
    rw [maskOf_exit]
    split
    · right; left; rfl
    · left; exact hm
  | send => left; exact hm
  | sendBlock => left; exact hm
  | recv => left; exact hm
  | recvBlock => left; exact hm
  | reply => left; exact hm
  | signal => left; exact hm
  | wait => left; exact hm
  | memCreate c o r h =>
    left; change (createPost s c o .memoryObject r h).maskOf p = _; rw [maskOf_create]; exact hm
  | asMap => left; exact hm
  | asUnmap => left; exact hm
  | memSeal => left; exact hm
  | setPrio => left; exact hm
  | maskSet q m' hq hw hk =>
    by_cases e : p = q
    · subst e
      right; right
      refine ⟨m', rfl, ?_, hw, fun h k hk' => hk h k (by rw [lookup_maskSetPost] at hk'; exact hk')⟩
      rw [maskOf_maskSetPost, if_pos rfl, hm]; rfl
    · left; rw [maskOf_maskSetPost, if_neg e]; exact hm
  | threadJoin => left; exact hm
  | threadLeave | threadLeaveLeader => left; exact hm

/-- **A new process mask is bounded by its creator and the ceiling.** -/
theorem new_mask_bounded {P : Plat} {s s' : St} (st : Step P s s') {p : Pid} {m' : Caps}
    (hn : s.maskOf p = none) (hm' : s'.maskOf p = some m') :
    ∃ c mc, s.maskOf c = some mc ∧ Within m' mc ∧ Within m' P.ceiling := by
  cases st with
  | create c o kind r h => rw [maskOf_create, hn] at hm'; cases hm'
  | copy c hs k hd r => rw [maskOf_derive, hn] at hm'; cases hm'
  | mint c hs k hd r b => rw [maskOf_derive, hn] at hm'; cases hm'
  | transfer c he ke hs k dst => rw [maskOf_derive, hn] at hm'; cases hm'
  | move c hs k hd => rw [maskOf_move, hn] at hm'; cases hm'
  | delete c h k => rw [maskOf_delete, hn] at hm'; cases hm'
  | revoke s' c h k _ R => rw [R.mask, hn] at hm'; cases hm'
  | spawn c m0 child verified o r h hm0 =>
    rw [maskOf_spawn] at hm'
    split at hm'
    · cases hm'
      exact ⟨c, m0, hm0,
        within_trans (within_and_left _ _) (within_and_right _ _), within_and_right _ _⟩
    · rw [hn] at hm'; cases hm'
  | exit q => rw [maskOf_exit] at hm'; split at hm' <;> simp_all
  | send => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | sendBlock => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | recv => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | recvBlock => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | reply => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | signal => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | wait => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | memCreate c o r h =>
    change (createPost s c o .memoryObject r h).maskOf p = _ at hm'
    rw [maskOf_create, hn] at hm'; cases hm'
  | asMap => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | asUnmap => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | memSeal => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | setPrio => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | maskSet q m0 =>
    rw [maskOf_maskSetPost] at hm'
    split at hm' <;> (try rw [hn] at hm') <;> cases hm'
  | threadJoin => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'
  | threadLeave | threadLeaveLeader => change s.maskOf p = _ at hm'; rw [hn] at hm'; cases hm'

/-! ### Revocation -/

/-- What a step of revoke leaves holds no capability derived from the revoked
    slot. -/
theorem desc_after_revoke {s s' : St} {a : Slot} (R : RevokePost s s' a) :
    ∀ {x}, Desc s' x a → Desc s x a := by
  intro x hd
  induction hd with
  | child hk hp => exact Desc.child (R.sub _ _ hk) hp
  | trans hk hp _ ih => exact Desc.trans (R.sub _ _ hk) hp (ih R)

/-- **Revocation completeness.** After `cap_revoke(a)`, no capability derived
    from `a` remains in any table. -/
theorem revocation_complete {s s' : St} {a : Slot} (R : RevokePost s s' a) (x : Slot) :
    ¬ Desc s' x a := by
  intro hd
  obtain ⟨k, hk⟩ := desc_occupied hd
  rw [R.cleared x (desc_after_revoke R hd)] at hk
  cases hk

/-- Revoke leaves the revoked capability itself in place. -/
theorem revoke_keeps_source {P : Plat} {s s' : St} (hr : Reachable P s) {a : Slot}
    (R : RevokePost s s' a) : s'.lookup a = s.lookup a :=
  R.kept a (derivation_acyclic hr a)

/-- **Deleting a slot in the middle hides nothing from its ancestors.** Every
    capability derived from `a` through the deleted slot is still derived from
    `a` afterwards, so a later revoke of `a` still reaches it. This is the
    property the re-linking in `cap_delete` exists for. -/
theorem delete_keeps_derivation {P : Plat} {s : St} (I : Inv P s) {x0 : Slot} {k : Cap}
    (hk : s.lookup x0 = some k) {a : Slot} (ha : a ≠ x0) {x : Slot} (hd : Desc s x a) :
    x ≠ x0 → Desc (deletePost s x0 k) x a := by
  have h0 : s.maskOf x0.pid ≠ none := maskOf_of_lookup hk
  have L := lookup_delete (k := k) h0
  -- the motive also says where the chain of the deleted slot goes
  suffices H : (x ≠ x0 → Desc (deletePost s x0 k) x a) ∧
      (x = x0 → k.parent = some a ∨ ∃ y, k.parent = some y ∧ y ≠ x0 ∧
        Desc (deletePost s x0 k) y a) from H.1
  induction hd with
  | @child x a' kx hkx hp =>
    constructor
    · intro hx
      have hpa : kx.parent ≠ some x0 := by rw [hp]; intro h; exact ha (Option.some.inj h)
      refine Desc.child (k := reparent x0 k.parent kx) ?_ ?_
      · rw [L, if_neg hx, lookup_some_eq hkx]
      · rw [reparent_parent_miss hpa, hp]
    · intro hx; subst hx; rw [hk] at hkx; cases hkx; left; exact hp
  | @trans x y a' kx hkx hp _ ih =>
    constructor
    · intro hx
      have hlx : (deletePost s x0 k).lookup x = some (reparent x0 k.parent kx) := by
        rw [L, if_neg hx, lookup_some_eq hkx]
      by_cases hy : y = x0
      · subst hy
        rcases (ih ha).2 rfl with hpa | ⟨y', hy', _, hd'⟩
        · exact Desc.child hlx (by rw [reparent_parent_hit hp, hpa])
        · exact Desc.trans hlx (by rw [reparent_parent_hit hp, hy']) hd'
      · have hpy : kx.parent ≠ some x0 := by rw [hp]; intro h; exact hy (Option.some.inj h)
        exact Desc.trans hlx (by rw [reparent_parent_miss hpy, hp]) ((ih ha).1 hy)
    · intro hx; subst hx; rw [hk] at hkx; cases hkx
      have hy : y ≠ x :=  by
        intro he; subst he
        obtain ⟨k', hk', _, _, _, hb⟩ := I.link _ _ _ hk hp
        rw [hk] at hk'; cases hk'; omega
      exact Or.inr ⟨y, hp, hy, (ih ha).1 hy⟩

/-! ### Authority -/

/-- **No step manufactures authority to an existing object.** Every capability
    after a step, to an object that existed before it, is a capability that
    was already held to that object with at least its rights. Only creation
    makes new authority, and only to a new object. -/
theorem authority_from_authority {P : Plat} {s s' : St} (st : Step P s s')
    {x : Slot} {k' : Cap} (hk' : s'.lookup x = some k') (hold : s.created k'.obj ≠ none) :
    ∃ y k, s.lookup y = some k ∧ k.obj = k'.obj ∧ k.kind = k'.kind ∧ Within k'.rights k.rights := by
  have same : s.lookup x = some k' → ∃ y k, s.lookup y = some k ∧ k.obj = k'.obj ∧
      k.kind = k'.kind ∧ Within k'.rights k.rights :=
    fun h => ⟨x, k', h, rfl, rfl, within_refl _⟩
  have repar : ∀ (z : Slot) (np : Option Slot) (k1 : Cap), s.lookup x = some k1 →
      k' = reparent z np k1 → ∃ y k, s.lookup y = some k ∧ k.obj = k'.obj ∧
        k.kind = k'.kind ∧ Within k'.rights k.rights := by
    intro z np k1 h1 he; subst he
    exact ⟨x, k1, h1, (reparent_obj _ _ _).symm, (reparent_kind _ _ _).symm,
      by rw [reparent_rights]; exact within_refl _⟩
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
    · cases hk'; exact ⟨_, k, hk, rfl, rfl, hr⟩
    · exact same hk'
  | mint c hs k hd r b hk hr _ _ hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_derive (by rw [hm]; simp)] at hk'
    split at hk'
    · cases hk'; exact ⟨_, k, hk, rfl, rfl, hr⟩
    · exact same hk'
  | transfer c he ke hs k dst hr _ _ _ _ _ hk hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_derive (by rw [hm]; simp)] at hk'
    split at hk'
    · cases hk'; exact ⟨_, k, hk, rfl, rfl, within_refl _⟩
    · exact same hk'
  | move c hs k hd hk hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_move (by rw [hm]; simp) (maskOf_of_lookup hk)] at hk'
    split at hk'
    · cases hk'; exact ⟨_, _, hk, rfl, rfl, within_refl _⟩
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
  | send => change s.lookup x = _ at hk'; exact same hk'
  | sendBlock => change s.lookup x = _ at hk'; exact same hk'
  | recv => change s.lookup x = _ at hk'; exact same hk'
  | recvBlock => change s.lookup x = _ at hk'; exact same hk'
  | reply => change s.lookup x = _ at hk'; exact same hk'
  | signal => change s.lookup x = _ at hk'; exact same hk'
  | wait => change s.lookup x = _ at hk'; exact same hk'
  | memCreate c o r h fs ho hl =>
    obtain ⟨m, hm, _⟩ := hl
    change (createPost s c o .memoryObject r h).lookup x = _ at hk'
    rw [lookup_create (by rw [hm]; simp)] at hk'
    split at hk'
    · cases hk'; exact absurd ho hold
    · exact same hk'
  | asMap => change s.lookup x = _ at hk'; exact same hk'
  | asUnmap => change s.lookup x = _ at hk'; exact same hk'
  | memSeal => change s.lookup x = _ at hk'; exact same hk'
  | setPrio => change s.lookup x = _ at hk'; exact same hk'
  | maskSet q m0 => rw [lookup_maskSetPost] at hk'; exact same hk'
  | threadJoin => change s.lookup x = _ at hk'; exact same hk'
  | threadLeave | threadLeaveLeader => change s.lookup x = _ at hk'; exact same hk'

/-- **A badge appears only by minting.** Every capability after a step, to an
    object that existed before it, has the badge of a capability already held
    to that object, or was minted in that step, in the table of the minter, from
    an unbadged endpoint or notification capability. With
    `delivery_authorized`, a badge a server receives was set by a holder of the
    unbadged capability: a client cannot forge one. -/
theorem badge_origin {P : Plat} {s s' : St} (st : Step P s s')
    {x : Slot} {k' : Cap} (hk' : s'.lookup x = some k') (hold : s.created k'.obj ≠ none) :
    ∃ y k, s.lookup y = some k ∧ k.obj = k'.obj ∧
      (k.badge = k'.badge ∨ (k.badge = 0 ∧ y.pid = x.pid ∧
        (k.kind = .endpoint ∨ k.kind = .notification))) := by
  have same : s.lookup x = some k' → ∃ y k, s.lookup y = some k ∧ k.obj = k'.obj ∧
      (k.badge = k'.badge ∨ (k.badge = 0 ∧ y.pid = x.pid ∧
        (k.kind = .endpoint ∨ k.kind = .notification))) :=
    fun h => ⟨x, k', h, rfl, Or.inl rfl⟩
  have repar : ∀ (z : Slot) (np : Option Slot) (k1 : Cap), s.lookup x = some k1 →
      k' = reparent z np k1 → ∃ y k, s.lookup y = some k ∧ k.obj = k'.obj ∧
        (k.badge = k'.badge ∨ (k.badge = 0 ∧ y.pid = x.pid ∧
          (k.kind = .endpoint ∨ k.kind = .notification))) := by
    intro z np k1 h1 he; subst he
    exact ⟨x, k1, h1, (reparent_obj _ _ _).symm, Or.inl (reparent_badge _ _ _).symm⟩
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
    · cases hk'; exact ⟨_, k, hk, rfl, Or.inl rfl⟩
    · exact same hk'
  | mint c hs k hd r b hk hr hkind hb hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_derive (by rw [hm]; simp)] at hk'
    split at hk'
    · rename_i hx; cases hk'; subst hx; exact ⟨_, k, hk, rfl, Or.inr ⟨hb, rfl, hkind⟩⟩
    · exact same hk'
  | transfer c he ke hs k dst hr _ _ _ _ _ hk hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_derive (by rw [hm]; simp)] at hk'
    split at hk'
    · cases hk'; exact ⟨_, k, hk, rfl, Or.inl rfl⟩
    · exact same hk'
  | move c hs k hd hk hl =>
    obtain ⟨m, hm, _⟩ := hl
    rw [lookup_move (by rw [hm]; simp) (maskOf_of_lookup hk)] at hk'
    split at hk'
    · cases hk'; exact ⟨_, _, hk, rfl, Or.inl rfl⟩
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
  | send => change s.lookup x = _ at hk'; exact same hk'
  | sendBlock => change s.lookup x = _ at hk'; exact same hk'
  | recv => change s.lookup x = _ at hk'; exact same hk'
  | recvBlock => change s.lookup x = _ at hk'; exact same hk'
  | reply => change s.lookup x = _ at hk'; exact same hk'
  | signal => change s.lookup x = _ at hk'; exact same hk'
  | wait => change s.lookup x = _ at hk'; exact same hk'
  | memCreate c o r h fs ho hl =>
    obtain ⟨m, hm, _⟩ := hl
    change (createPost s c o .memoryObject r h).lookup x = _ at hk'
    rw [lookup_create (by rw [hm]; simp)] at hk'
    split at hk'
    · cases hk'; exact absurd ho hold
    · exact same hk'
  | asMap => change s.lookup x = _ at hk'; exact same hk'
  | asUnmap => change s.lookup x = _ at hk'; exact same hk'
  | memSeal => change s.lookup x = _ at hk'; exact same hk'
  | setPrio => change s.lookup x = _ at hk'; exact same hk'
  | maskSet q m0 => rw [lookup_maskSetPost] at hk'; exact same hk'
  | threadJoin => change s.lookup x = _ at hk'; exact same hk'
  | threadLeave | threadLeaveLeader => change s.lookup x = _ at hk'; exact same hk'

/-! ### Process names -/

/-- **A new process has exactly one name.** Right after `process_create`, the
    only object that names the child is the one just created, so no
    capability left over from an earlier process with the same pid reaches
    it. -/
theorem fresh_process_named_once {P : Plat} {s : St} (I : Inv P s) {c child : Pid} {m : Caps}
    {o : ObjRef} {r : Rights} {h : Handle} (hch : s.maskOf child = none) (o' : ObjRef)
    (ho' : (spawnPost s c child m o r h).procObj o' = some child) : o' = o := by
  have : (spawnPost s c child m o r h).procObj = setF s.procObj o (some child) := rfl
  rw [this, setF_apply] at ho'
  split at ho'
  · assumption
  · exact absurd hch (I.pobj o' child ho').1

/-- After a process exits, no object names it. -/
theorem exit_unnames (s : St) (p : Pid) (o : ObjRef) : (exitPost s p).procObj o ≠ some p := by
  show (if s.procObj o = some p then none else s.procObj o) ≠ some p
  split
  · simp
  · assumption

end Formal.Cap
