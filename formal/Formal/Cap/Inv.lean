/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The invariant holds at boot and every capability call preserves it, so it
holds in every reachable state.
-/

import Formal.Cap.Lookup

namespace Formal.Cap

open St

theorem init_lookup (P : Plat) (x : Slot) : (init P).lookup x = none := by
  unfold St.lookup init; dsimp only; split <;> rfl

theorem init_maskOf (P : Plat) (p : Pid) :
    (init P).maskOf p = if p = 1 then some P.ceiling else none := by
  unfold St.maskOf init; dsimp only; split <;> rfl

theorem inv_init (P : Plat) : Inv P (init P) where
  ceil := by
    intro p m h
    rw [init_maskOf] at h
    split at h
    · cases h; exact within_refl _
    · cases h
  cls := by intro x k h; rw [init_lookup] at h; cases h
  origin := by intro x k h; rw [init_lookup] at h; cases h
  link := by intro x k y h; rw [init_lookup] at h; cases h
  born := by intro x k h; rw [init_lookup] at h; cases h
  valid := by intro x k h; rw [init_lookup] at h; cases h
  pobj := by intro o p h; cases h

/-- An object with no record has no capability. -/
theorem obj_ne_of_fresh {P : Plat} {s : St} (I : Inv P s) {o : ObjRef} (ho : s.created o = none)
    {x : Slot} {k : Cap} (hk : s.lookup x = some k) : k.obj ≠ o := by
  intro he
  obtain ⟨r', hr', _⟩ := I.origin x k hk
  rw [he, ho] at hr'
  cases hr'

theorem ne_of_lookup {s : St} {x y : Slot} {k : Cap} (hx : s.lookup x = some k)
    (hy : s.lookup y = none) : x ≠ y := by
  intro he; subst he; rw [hx] at hy; cases hy

/-! ### create -/

theorem inv_create {P : Plat} {s : St} {c : Pid} {o : ObjRef} {kind : Kind} {r : Rights}
    {h : Handle} (I : Inv P s) (ho : s.created o = none) (hl : Lands P s ⟨c, h⟩ (P.classOf o kind)) :
    Inv P (createPost s c o kind r h) := by
  obtain ⟨m, hm, h0, hsl, he, hcls⟩ := hl
  have hc : s.maskOf c ≠ none := by rw [hm]; simp
  have L := lookup_create (s := s) (o := o) (kind := kind) (r := r) (h := h) hc
  have M := maskOf_create s c o kind r h
  have Cr : (createPost s c o kind r h).created = setF s.created o (some (kind, r)) := rfl
  have Ck : (createPost s c o kind r h).clock = s.clock + 1 := rfl
  have Po : (createPost s c o kind r h).procObj = s.procObj := rfl
  constructor
  · intro p m' h'; rw [M] at h'; exact I.ceil p m' h'
  · intro x k hk
    rw [L] at hk; rw [M]
    split at hk
    · rename_i hx; subst hx; cases hk; exact ⟨m, hm, hcls⟩
    · exact I.cls x k hk
  · intro x k hk
    rw [L] at hk; rw [Cr]
    split at hk
    · cases hk; exact ⟨r, by simp [Cap.root], within_refl _⟩
    · obtain ⟨r', hr', hw⟩ := I.origin x k hk
      refine ⟨r', ?_, hw⟩
      rw [setF_apply, if_neg (obj_ne_of_fresh I ho hk)]; exact hr'
  · intro x k y hk hp
    rw [L] at hk
    split at hk
    · cases hk; cases hp
    · obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k y hk hp
      refine ⟨k', ?_, h1, h2, h3, h4⟩
      rw [L, if_neg (ne_of_lookup hk' he)]; exact hk'
  · intro x k hk
    rw [L] at hk; rw [Ck]
    split at hk
    · cases hk; simp [Cap.root]
    · have := I.born x k hk; omega
  · intro x k hk
    rw [L] at hk
    split at hk
    · rename_i hx; subst hx; exact ⟨h0, hsl⟩
    · exact I.valid x k hk
  · intro o' p hp
    rw [Po] at hp
    obtain ⟨h1, r', h2⟩ := I.pobj o' p hp
    refine ⟨by rw [M]; exact h1, r', ?_⟩
    rw [Cr, setF_apply, if_neg]; exact h2
    intro he'; subst he'; rw [ho] at h2; cases h2

/-! ### derive: copy, mint and transfer -/

theorem inv_derive {P : Plat} {s : St} {src dst : Slot} {k : Cap} {r : Rights} {b : Badge}
    (I : Inv P s) (hk : s.lookup src = some k) (hr : Within r k.rights)
    (hl : Lands P s dst (P.classOf k.obj k.kind)) :
    Inv P (derivePost s src dst k r b) := by
  obtain ⟨m, hm, h0, hsl, he, hcls⟩ := hl
  have hd : s.maskOf dst.pid ≠ none := by rw [hm]; simp
  have L := lookup_derive (s := s) (src := src) (k := k) (r := r) (b := b) hd
  have M := maskOf_derive s src dst k r b
  have Cr : (derivePost s src dst k r b).created = s.created := rfl
  have Ck : (derivePost s src dst k r b).clock = s.clock + 1 := rfl
  have Po : (derivePost s src dst k r b).procObj = s.procObj := rfl
  have hsd : src ≠ dst := ne_of_lookup hk he
  constructor
  · intro p m' h'; rw [M] at h'; exact I.ceil p m' h'
  · intro x k0 hk0
    rw [L] at hk0; rw [M]
    split at hk0
    · rename_i hx; subst hx; cases hk0; exact ⟨m, hm, hcls⟩
    · exact I.cls x k0 hk0
  · intro x k0 hk0
    rw [L] at hk0; rw [Cr]
    split at hk0
    · cases hk0
      obtain ⟨r', hr', hw⟩ := I.origin src k hk
      exact ⟨r', hr', within_trans hr hw⟩
    · exact I.origin x k0 hk0
  · intro x k0 y hk0 hp
    rw [L] at hk0
    split at hk0
    · cases hk0
      cases hp
      refine ⟨k, ?_, rfl, rfl, hr, I.born src k hk⟩
      rw [L, if_neg hsd]; exact hk
    · obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k0 y hk0 hp
      refine ⟨k', ?_, h1, h2, h3, h4⟩
      rw [L, if_neg (ne_of_lookup hk' he)]; exact hk'
  · intro x k0 hk0
    rw [L] at hk0; rw [Ck]
    split at hk0
    · cases hk0; simp
    · have := I.born x k0 hk0; omega
  · intro x k0 hk0
    rw [L] at hk0
    split at hk0
    · rename_i hx; subst hx; exact ⟨h0, hsl⟩
    · exact I.valid x k0 hk0
  · intro o' p hp
    rw [Po] at hp
    obtain ⟨h1, h2⟩ := I.pobj o' p hp
    exact ⟨by rw [M]; exact h1, by rw [Cr]; exact h2⟩

/-! ### move -/

theorem inv_move {P : Plat} {s : St} {src dst : Slot} {k : Cap}
    (I : Inv P s) (hk : s.lookup src = some k)
    (hl : Lands P s dst (P.classOf k.obj k.kind)) :
    Inv P (movePost s src dst k) := by
  obtain ⟨m, hm, h0, hsl, he, hcls⟩ := hl
  have hd : s.maskOf dst.pid ≠ none := by rw [hm]; simp
  have hs : s.maskOf src.pid ≠ none := maskOf_of_lookup hk
  have L := lookup_move (k := k) hd hs
  have M := maskOf_move s src dst k
  have Cr : (movePost s src dst k).created = s.created := rfl
  have Ck : (movePost s src dst k).clock = s.clock + 1 := rfl
  have Po : (movePost s src dst k).procObj = s.procObj := rfl
  have hsd : src ≠ dst := ne_of_lookup hk he
  constructor
  · intro p m' h'; rw [M] at h'; exact I.ceil p m' h'
  · intro x k0 hk0
    rw [L] at hk0; rw [M]
    split at hk0
    · rename_i hx; subst hx; cases hk0; exact ⟨m, hm, hcls⟩
    · split at hk0
      · cases hk0
      · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
        rw [reparent_obj, reparent_kind]; exact I.cls x k1 hk1
  · intro x k0 hk0
    rw [L] at hk0; rw [Cr]
    split at hk0
    · cases hk0; exact I.origin src k hk
    · split at hk0
      · cases hk0
      · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
        rw [reparent_obj, reparent_kind, reparent_rights]; exact I.origin x k1 hk1
  · intro x k0 y hk0 hp
    -- where a surviving parent `y` (neither `src` nor `dst`) now is
    have surv : ∀ k', s.lookup y = some k' → y ≠ src →
        (movePost s src dst k).lookup y = some (reparent src (some dst) k') := by
      intro k' hk' hys
      rw [L, if_neg (ne_of_lookup hk' he), if_neg hys, lookup_some_eq hk']
    rw [L] at hk0
    split at hk0
    · cases hk0
      obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link src k y hk hp
      have hys : y ≠ src := by
        intro hy; subst hy; rw [hk] at hk'; cases hk'; omega
      refine ⟨_, surv k' hk' hys, ?_, ?_, ?_, ?_⟩
      · rw [reparent_obj]; exact h1
      · rw [reparent_kind]; exact h2
      · rw [reparent_rights]; exact h3
      · rw [reparent_born]; exact h4
    · split at hk0
      · cases hk0
      · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
        by_cases hpar : k1.parent = some src
        · rw [reparent_parent_hit hpar] at hp
          cases hp
          obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k1 src hk1 hpar
          rw [hk] at hk'; cases hk'
          refine ⟨k, ?_, ?_, ?_, ?_, ?_⟩
          · rw [L, if_pos rfl]
          · rw [reparent_obj]; exact h1
          · rw [reparent_kind]; exact h2
          · rw [reparent_rights]; exact h3
          · rw [reparent_born]; exact h4
        · rw [reparent_parent_miss hpar] at hp
          obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k1 y hk1 hp
          have hys : y ≠ src := by intro hy; subst hy; exact hpar hp
          refine ⟨_, surv k' hk' hys, ?_, ?_, ?_, ?_⟩
          · rw [reparent_obj, reparent_obj]; exact h1
          · rw [reparent_kind, reparent_kind]; exact h2
          · rw [reparent_rights, reparent_rights]; exact h3
          · rw [reparent_born, reparent_born]; exact h4
  · intro x k0 hk0
    rw [L] at hk0; rw [Ck]
    split at hk0
    · cases hk0; have := I.born src k hk; omega
    · split at hk0
      · cases hk0
      · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
        rw [reparent_born]; have := I.born x k1 hk1; omega
  · intro x k0 hk0
    rw [L] at hk0
    split at hk0
    · rename_i hx; subst hx; exact ⟨h0, hsl⟩
    · split at hk0
      · cases hk0
      · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
        exact I.valid x k1 hk1
  · intro o' p hp
    rw [Po] at hp
    obtain ⟨h1, h2⟩ := I.pobj o' p hp
    exact ⟨by rw [M]; exact h1, by rw [Cr]; exact h2⟩

/-! ### delete -/

theorem inv_delete {P : Plat} {s : St} {x0 : Slot} {k : Cap}
    (I : Inv P s) (hk : s.lookup x0 = some k) : Inv P (deletePost s x0 k) := by
  have h0 : s.maskOf x0.pid ≠ none := maskOf_of_lookup hk
  have L := lookup_delete (k := k) h0
  have M := maskOf_delete s x0 k
  have Cr : (deletePost s x0 k).created = s.created := rfl
  have Ck : (deletePost s x0 k).clock = s.clock + 1 := rfl
  have Po : (deletePost s x0 k).procObj = s.procObj := rfl
  -- a slot other than `x0` that held `k'` now holds its re-linked copy
  have surv : ∀ y k', s.lookup y = some k' → y ≠ x0 →
      (deletePost s x0 k).lookup y = some (reparent x0 k.parent k') := by
    intro y k' hk' hy
    rw [L, if_neg hy, lookup_some_eq hk']
  constructor
  · intro p m' h'; rw [M] at h'; exact I.ceil p m' h'
  · intro x k0 hk0
    rw [L] at hk0; rw [M]
    split at hk0
    · cases hk0
    · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
      rw [reparent_obj, reparent_kind]; exact I.cls x k1 hk1
  · intro x k0 hk0
    rw [L] at hk0; rw [Cr]
    split at hk0
    · cases hk0
    · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
      rw [reparent_obj, reparent_kind, reparent_rights]; exact I.origin x k1 hk1
  · intro x k0 y hk0 hp
    rw [L] at hk0
    split at hk0
    · cases hk0
    · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
      by_cases hpar : k1.parent = some x0
      · -- re-linked to the grandparent
        rw [reparent_parent_hit hpar] at hp
        obtain ⟨kp, hkp, p1, p2, p3, p4⟩ := I.link x k1 x0 hk1 hpar
        rw [hk] at hkp; cases hkp
        obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x0 k y hk hp
        have hy : y ≠ x0 := by intro hy; subst hy; rw [hk] at hk'; cases hk'; omega
        refine ⟨_, surv y k' hk' hy, ?_, ?_, ?_, ?_⟩
        · rw [reparent_obj, reparent_obj, h1, p1]
        · rw [reparent_kind, reparent_kind, h2, p2]
        · rw [reparent_rights, reparent_rights]; exact within_trans p3 h3
        · rw [reparent_born, reparent_born]; omega
      · rw [reparent_parent_miss hpar] at hp
        obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k1 y hk1 hp
        have hy : y ≠ x0 := by intro hy; subst hy; exact hpar hp
        refine ⟨_, surv y k' hk' hy, ?_, ?_, ?_, ?_⟩
        · rw [reparent_obj, reparent_obj]; exact h1
        · rw [reparent_kind, reparent_kind]; exact h2
        · rw [reparent_rights, reparent_rights]; exact h3
        · rw [reparent_born, reparent_born]; exact h4
  · intro x k0 hk0
    rw [L] at hk0; rw [Ck]
    split at hk0
    · cases hk0
    · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
      rw [reparent_born]; have := I.born x k1 hk1; omega
  · intro x k0 hk0
    rw [L] at hk0
    split at hk0
    · cases hk0
    · obtain ⟨k1, hk1, rfl⟩ := bind_some_inv hk0
      exact I.valid x k1 hk1
  · intro o' p hp
    rw [Po] at hp
    obtain ⟨h1, h2⟩ := I.pobj o' p hp
    exact ⟨by rw [M]; exact h1, by rw [Cr]; exact h2⟩

/-! ### revoke -/

/-- What revoke leaves was there before and is not derived from the revoked slot. -/
theorem revoke_survivor {s s' : St} {a x : Slot} {k : Cap} (R : RevokePost s s' a)
    (hk : s'.lookup x = some k) : s.lookup x = some k ∧ ¬ Desc s x a := by
  refine ⟨R.sub x k hk, fun hd => ?_⟩
  rw [R.cleared x hd] at hk; cases hk

theorem inv_revoke {P : Plat} {s s' : St} {a : Slot} (I : Inv P s) (R : RevokePost s s' a) :
    Inv P s' := by
  constructor
  · intro p m h; rw [R.mask] at h; exact I.ceil p m h
  · intro x k hk; rw [R.mask]; exact I.cls x k (R.sub x k hk)
  · intro x k hk; rw [R.created]; exact I.origin x k (R.sub x k hk)
  · intro x k y hk hp
    obtain ⟨hk0, hnd⟩ := revoke_survivor R hk
    obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k y hk0 hp
    have hy : ¬ Desc s y a := fun hd => hnd (Desc.trans hk0 hp hd)
    exact ⟨k', by rw [R.kept y hy]; exact hk', h1, h2, h3, h4⟩
  · intro x k hk; rw [R.clock]; have := I.born x k (R.sub x k hk); omega
  · intro x k hk; exact I.valid x k (R.sub x k hk)
  · intro o p hp
    rw [R.procObj] at hp
    obtain ⟨h1, h2⟩ := I.pobj o p hp
    exact ⟨by rw [R.mask]; exact h1, by rw [R.created]; exact h2⟩

/-! ### spawn -/

theorem inv_spawn {P : Plat} {s : St} {c : Pid} {m : Caps} {child : Pid} {verified : Caps}
    {o : ObjRef} {r : Rights} {h : Handle}
    (I : Inv P s) (hm : s.maskOf c = some m) (hch : s.maskOf child = none)
    (ho : s.created o = none) (h0 : 0 < h) (hsl : h < P.slots) (he : s.lookup ⟨c, h⟩ = none)
    (hcls : has m (P.classOf o .process) = true) :
    Inv P (spawnPost s c child (verified &&& m &&& P.ceiling) o r h) := by
  have hc : s.maskOf c ≠ none := by rw [hm]; simp
  have hne : c ≠ child := by intro he'; subst he'; rw [hm] at hch; cases hch
  have L := lookup_spawn (m := verified &&& m &&& P.ceiling) (o := o) (r := r) (h := h) hc hne
  have M := maskOf_spawn s c child (verified &&& m &&& P.ceiling) o r h
  have Cr : (spawnPost s c child (verified &&& m &&& P.ceiling) o r h).created =
      setF s.created o (some (.process, r)) := rfl
  have Ck : (spawnPost s c child (verified &&& m &&& P.ceiling) o r h).clock = s.clock + 1 := rfl
  have Po : (spawnPost s c child (verified &&& m &&& P.ceiling) o r h).procObj =
      setF s.procObj o (some child) := rfl
  have notchild : ∀ x k, s.lookup x = some k → x.pid ≠ child := by
    intro x k hk hx; have := maskOf_of_lookup hk; rw [hx, hch] at this; exact this rfl
  constructor
  · intro p m' h'
    rw [M] at h'
    split at h'
    · cases h'; exact within_and_right _ _
    · exact I.ceil p m' h'
  · intro x k hk
    rw [L] at hk; rw [M]
    split at hk
    · rename_i hx; subst hx; cases hk
      rw [if_neg hne]; exact ⟨m, hm, hcls⟩
    · split at hk
      · cases hk
      · rw [if_neg (notchild x k hk)]; exact I.cls x k hk
  · intro x k hk
    rw [L] at hk; rw [Cr]
    split at hk
    · cases hk; exact ⟨r, by simp [Cap.root], within_refl _⟩
    · split at hk
      · cases hk
      · obtain ⟨r', hr', hw⟩ := I.origin x k hk
        refine ⟨r', ?_, hw⟩
        rw [setF_apply, if_neg (obj_ne_of_fresh I ho hk)]; exact hr'
  · intro x k y hk hp
    rw [L] at hk
    split at hk
    · cases hk; cases hp
    · split at hk
      · cases hk
      · obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k y hk hp
        refine ⟨k', ?_, h1, h2, h3, h4⟩
        rw [L, if_neg (ne_of_lookup hk' he), if_neg (notchild y k' hk')]; exact hk'
  · intro x k hk
    rw [L] at hk; rw [Ck]
    split at hk
    · cases hk; simp [Cap.root]
    · split at hk
      · cases hk
      · have := I.born x k hk; omega
  · intro x k hk
    rw [L] at hk
    split at hk
    · rename_i hx; subst hx; exact ⟨h0, hsl⟩
    · split at hk
      · cases hk
      · exact I.valid x k hk
  · intro o' p hp
    rw [Po, setF_apply] at hp
    split at hp
    · rename_i ho'; subst ho'; cases hp
      refine ⟨by rw [M, if_pos rfl]; simp, r, by rw [Cr]; simp⟩
    · rename_i ho'
      obtain ⟨h1, r', h2⟩ := I.pobj o' p hp
      refine ⟨?_, r', ?_⟩
      · rw [M]; split
        · simp
        · exact h1
      · rw [Cr, setF_apply, if_neg ho']; exact h2

/-! ### exit -/

theorem inv_exit {P : Plat} {s : St} {p : Pid} (I : Inv P s)
    (hempty : ∀ h, s.lookup ⟨p, h⟩ = none) : Inv P (exitPost s p) := by
  have L := lookup_exit s p
  have M := maskOf_exit s p
  have Cr : (exitPost s p).created = s.created := rfl
  have Ck : (exitPost s p).clock = s.clock + 1 := rfl
  have Po : ∀ o, (exitPost s p).procObj o = if s.procObj o = some p then none else s.procObj o :=
    fun _ => rfl
  have notp : ∀ x k, s.lookup x = some k → x.pid ≠ p := by
    intro x k hk hx
    have := hempty x.handle
    rw [← hx] at this
    rw [hk] at this; cases this
  constructor
  · intro q m h
    rw [M] at h
    split at h
    · cases h
    · exact I.ceil q m h
  · intro x k hk
    rw [L] at hk
    split at hk
    · cases hk
    · rename_i hx; rw [M, if_neg hx]; exact I.cls x k hk
  · intro x k hk
    rw [L] at hk; rw [Cr]
    split at hk
    · cases hk
    · exact I.origin x k hk
  · intro x k y hk hp
    rw [L] at hk
    split at hk
    · cases hk
    · obtain ⟨k', hk', h1, h2, h3, h4⟩ := I.link x k y hk hp
      exact ⟨k', by rw [L, if_neg (notp y k' hk')]; exact hk', h1, h2, h3, h4⟩
  · intro x k hk
    rw [L] at hk; rw [Ck]
    split at hk
    · cases hk
    · have := I.born x k hk; omega
  · intro x k hk
    rw [L] at hk
    split at hk
    · cases hk
    · exact I.valid x k hk
  · intro o q hq
    rw [Po] at hq
    split at hq
    · cases hq
    · rename_i hnp
      obtain ⟨h1, h2⟩ := I.pobj o q hq
      have hqp : q ≠ p := by intro he; subst he; exact hnp hq
      exact ⟨by rw [M, if_neg hqp]; exact h1, by rw [Cr]; exact h2⟩

/-! ### IPC steps

The IPC calls change only IPC state, so the capability invariant carries
over unchanged. -/

theorem inv_of_same_caps {P : Plat} {s s' : St} (I : Inv P s) (hp : s'.procs = s.procs)
    (hc : s'.created = s.created) (ho : s'.procObj = s.procObj) (hk : s'.clock = s.clock + 1) :
    Inv P s' := by
  have L : ∀ x, s'.lookup x = s.lookup x := fun x => by unfold St.lookup; rw [hp]
  have M : ∀ p, s'.maskOf p = s.maskOf p := fun p => by unfold St.maskOf; rw [hp]
  constructor
  · intro p m h; rw [M] at h; exact I.ceil p m h
  · intro x k h; rw [L] at h; rw [M]; exact I.cls x k h
  · intro x k h; rw [L] at h; rw [hc]; exact I.origin x k h
  · intro x k y h hp'
    rw [L] at h
    obtain ⟨k', h1, h2⟩ := I.link x k y h hp'
    exact ⟨k', by rw [L]; exact h1, h2⟩
  · intro x k h; rw [L] at h; rw [hk]; have := I.born x k h; omega
  · intro x k h; rw [L] at h; exact I.valid x k h
  · intro o p h; rw [ho] at h
    obtain ⟨h1, h2⟩ := I.pobj o p h
    exact ⟨by rw [M]; exact h1, by rw [hc]; exact h2⟩

/-- The capability invariant reads no memory or IPC state. -/
theorem inv_of_agree {P : Plat} {s s' : St} (I : Inv P s) (hp : s'.procs = s.procs)
    (hc : s'.created = s.created) (ho : s'.procObj = s.procObj) (hk : s'.clock = s.clock) :
    Inv P s' := by
  have L : ∀ x, s'.lookup x = s.lookup x := fun x => by unfold St.lookup; rw [hp]
  have M : ∀ p, s'.maskOf p = s.maskOf p := fun p => by unfold St.maskOf; rw [hp]
  constructor
  · intro p m h; rw [M] at h; exact I.ceil p m h
  · intro x k h; rw [L] at h; rw [M]; exact I.cls x k h
  · intro x k h; rw [L] at h; rw [hc]; exact I.origin x k h
  · intro x k y h hp'
    rw [L] at h
    obtain ⟨k', h1, h2⟩ := I.link x k y h hp'
    exact ⟨k', by rw [L]; exact h1, h2⟩
  · intro x k h; rw [L] at h; rw [hk]; exact I.born x k h
  · intro x k h; rw [L] at h; exact I.valid x k h
  · intro o p h; rw [ho] at h
    obtain ⟨h1, h2⟩ := I.pobj o p h
    exact ⟨by rw [M]; exact h1, by rw [hc]; exact h2⟩

/-- A mask set within the ceiling that admits every held capability keeps
    the invariant: no capability, object or link changes. -/
theorem inv_maskSet {P : Plat} {s : St} {p : Pid} {m : Caps} (I : Inv P s)
    (hp : s.maskOf p ≠ none) (hw : Within m P.ceiling)
    (hk : ∀ h k, s.lookup ⟨p, h⟩ = some k → has m (P.classOf k.obj k.kind) = true) :
    Inv P (maskSetPost s p m) := by
  have L : ∀ x, (maskSetPost s p m).lookup x = s.lookup x := lookup_maskSetPost s p m
  constructor
  · intro q m' h
    rw [maskOf_maskSetPost] at h
    split at h
    · cases e : s.maskOf q <;> rw [e] at h <;> simp at h; subst h; exact hw
    · exact I.ceil q m' h
  · intro x k h
    rw [L] at h
    rw [maskOf_maskSetPost]
    split
    · rename_i e
      obtain ⟨m0, hm0, -⟩ := I.cls x k h
      refine ⟨m, by rw [hm0]; rfl, ?_⟩
      have : x = ⟨p, x.handle⟩ := by cases x; simp_all
      rw [this] at h
      exact hk _ _ h
    · exact I.cls x k h
  · intro x k h; rw [L] at h; exact I.origin x k h
  · intro x k y h hp'
    rw [L] at h
    obtain ⟨k', h1, h2⟩ := I.link x k y h hp'
    exact ⟨k', by rw [L]; exact h1, h2⟩
  · intro x k h; rw [L] at h; exact I.born x k h
  · intro x k h; rw [L] at h; exact I.valid x k h
  · intro o q h
    obtain ⟨h1, h2⟩ := I.pobj o q h
    refine ⟨?_, h2⟩
    rw [maskOf_maskSetPost]; split
    · cases e : s.maskOf q <;> simp_all
    · exact h1

/-! ### every step, every reachable state -/

theorem inv_step {P : Plat} {s s' : St} (I : Inv P s) (st : Step P s s') : Inv P s' := by
  cases st with
  | create c o kind r h ho _ hl => exact inv_create I ho hl
  | copy c hs k hd r hk hr hl => exact inv_derive I hk hr hl
  | mint c hs k hd r b hk hr _ _ hl => exact inv_derive I hk hr hl
  | transfer c he ke hs k dst hr _ _ _ _ _ hk hl => exact inv_derive I hk (within_refl _) hl
  | move c hs k hd hk hl => exact inv_move I hk hl
  | delete c h k hk => exact inv_delete I hk
  | revoke _ c h k _ R => exact inv_revoke I R
  | spawn c m child verified o r h hm _ hch ho h0 hsl he hcls =>
    exact inv_spawn I hm hch.2 ho h0 hsl he hcls
  | exit p _ hempty => exact inv_exit I hempty
  | send => exact inv_of_same_caps I rfl rfl rfl rfl
  | sendBlock => exact inv_of_same_caps I rfl rfl rfl rfl
  | recv => exact inv_of_same_caps I rfl rfl rfl rfl
  | recvBlock => exact inv_of_same_caps I rfl rfl rfl rfl
  | reply => exact inv_of_same_caps I rfl rfl rfl rfl
  | signal => exact inv_of_same_caps I rfl rfl rfl rfl
  | wait => exact inv_of_same_caps I rfl rfl rfl rfl
  | memCreate c o r h fs ho hl =>
    exact inv_of_agree (inv_create (r := r) I ho hl) rfl rfl rfl rfl
  | asMap => exact inv_of_same_caps I rfl rfl rfl rfl
  | asUnmap => exact inv_of_same_caps I rfl rfl rfl rfl
  | memSeal => exact inv_of_same_caps I rfl rfl rfl rfl
  | setPrio => exact inv_of_same_caps I rfl rfl rfl rfl
  | maskSet p m hp hw hk => exact inv_maskSet I hp hw hk
  | threadJoin => exact inv_of_agree I rfl rfl rfl rfl
  | threadLeave | threadLeaveLeader => exact inv_of_agree I rfl rfl rfl rfl

theorem inv_reachable {P : Plat} {s : St} (h : Reachable P s) : Inv P s := by
  induction h with
  | boot => exact inv_init P
  | step _ st ih => exact inv_step ih st

end Formal.Cap
