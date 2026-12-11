/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Authority confinement with labels (M3, proof target F3), for objects a step
creates as well as those it finds.

- `fresh_unique`: after a step, an object that did not exist before it is held
  in exactly one slot, the one the step put its root capability in. So the
  the label of the creator is well defined for every new object.
- `label_confinement`: with a policy over labels that is closed under transfer
  over a shared endpoint and lets every label hold its own, and a labelling
  that gives each new object the label of its holder, every edge of the authority
  graph after a step is within the policy if every edge before it was.
- `label_confinement_reachable`: the same from any reachable state.

It is a theorem about the specification; it reaches the running kernel
through the M2 refinement.
-/

import Formal.Cap.Integrity

namespace Formal.Cap

open St

private theorem not_fresh {P : Plat} {s : St} (I : Inv P s) {o : ObjRef} (ho : s.created o = none)
    {y : Slot} {k : Cap} (hy : s.lookup y = some k) : k.obj ≠ o :=
  obj_ne_of_fresh I ho hy

private theorem fresh_put {P : Plat} {s s' : St} (I : Inv P s) {d : Slot} {kn : Cap}
    (L : ∀ x, s'.lookup x = if x = d then some kn else s.lookup x) {o : ObjRef}
    (ho : s.created o = none) {y : Slot} {k : Cap} (hy : s'.lookup y = some k)
    (hk : k.obj = o) : y = d := by
  apply Classical.byContradiction; intro hne
  rw [L, if_neg hne] at hy
  exact not_fresh I ho hy hk

/-- Every capability after the step names an object some capability named before. -/
private theorem fresh_none {P : Plat} {s s' : St} (I : Inv P s)
    (H : ∀ y k, s'.lookup y = some k → ∃ z k0, s.lookup z = some k0 ∧ k0.obj = k.obj)
    {o : ObjRef} (ho : s.created o = none) {y : Slot} {k : Cap} (hy : s'.lookup y = some k)
    (hk : k.obj = o) : False := by
  obtain ⟨z, k0, h1, h2⟩ := H y k hy
  exact not_fresh I ho h1 (h2.trans hk)

private theorem lookup_none_mask {s : St} {x : Slot} (h : s.maskOf x.pid = none) :
    s.lookup x = none := by
  unfold St.maskOf at h; unfold St.lookup
  cases hp : s.procs x.pid with
  | none => rfl
  | some _ => rw [hp] at h; cases h

/-- **A new object is held in one slot.** -/
theorem fresh_unique {P : Plat} {s s' : St} (I : Inv P s) (st : Step P s s') {o : ObjRef}
    (ho : s.created o = none) {x y : Slot} {k k' : Cap} (hx : s'.lookup x = some k)
    (hy : s'.lookup y = some k') (hk : k.obj = o) (hk' : k'.obj = o) : x = y := by
  cases st with
  | create c o' kind r h _ _ hl _ =>
    obtain ⟨m, hm, -⟩ := hl
    have L := lookup_create (o := o') (kind := kind) (r := r) (h := h) (by rw [hm]; simp)
    rw [fresh_put I L ho hx hk, fresh_put I L ho hy hk']
  | memCreate c o' r h fs _ hl _ _ =>
    obtain ⟨m, hm, -⟩ := hl
    have L := fun x => lookup_create (s := s) (o := o') (kind := .memoryObject) (r := r) (h := h)
      (by rw [hm]; simp) x
    rw [fresh_put I L ho hx hk, fresh_put I L ho hy hk']
  | spawn c m child verified o' r h hm _ hch _ _ _ _ _ _ =>
    have hne : c ≠ child := by intro e; subst e; have h2 := hch.2; rw [hm] at h2; cases h2
    have L : ∀ x, (spawnPost s c child (verified &&& m &&& P.ceiling) o' r h).lookup x =
        if x = ⟨c, h⟩ then some (Cap.root o' .process r s.clock) else s.lookup x := fun x => by
      rw [lookup_spawn (by rw [hm]; simp) hne]
      by_cases h1 : x = ⟨c, h⟩
      · simp [h1]
      · by_cases h2 : x.pid = child
        · simp [h1, h2, lookup_none_mask (s := s) (x := x) (by rw [h2]; exact hch.2)]
        · simp [h1, h2]
    rw [fresh_put I L ho hx hk, fresh_put I L ho hy hk']
  | copy c hs k0 hd r hk0 _ hl _ | mint c hs k0 hd r _ hk0 _ _ _ hl _ =>
    obtain ⟨m, hm, -⟩ := hl
    refine (fresh_none I (fun z kz hz => ?_) ho hx hk).elim
    rw [lookup_derive (by rw [hm]; simp)] at hz
    split at hz
    · cases hz; exact ⟨_, k0, hk0, rfl⟩
    · exact ⟨z, kz, hz, rfl⟩
  | transfer c he ke hs k0 dst hr _ _ _ _ _ hk0 hl _ =>
    obtain ⟨m, hm, -⟩ := hl
    refine (fresh_none I (fun z kz hz => ?_) ho hx hk).elim
    rw [lookup_derive (by rw [hm]; simp)] at hz
    split at hz
    · cases hz; exact ⟨_, k0, hk0, rfl⟩
    · exact ⟨z, kz, hz, rfl⟩
  | move c hs k0 hd hk0 hl _ =>
    obtain ⟨m, hm, -⟩ := hl
    refine (fresh_none I (fun z kz hz => ?_) ho hx hk).elim
    rw [lookup_move (by rw [hm]; simp) (maskOf_of_lookup hk0)] at hz
    split at hz
    · cases hz; exact ⟨_, k0, hk0, rfl⟩
    · split at hz
      · cases hz
      · obtain ⟨k1, h1, he⟩ := bind_some_inv hz
        exact ⟨z, k1, h1, by rw [he, reparent_obj]⟩
  | delete c h k0 hk0 _ =>
    refine (fresh_none I (fun z kz hz => ?_) ho hx hk).elim
    rw [lookup_delete (maskOf_of_lookup hk0)] at hz
    split at hz
    · cases hz
    · obtain ⟨k1, h1, he⟩ := bind_some_inv hz
      exact ⟨z, k1, h1, by rw [he, reparent_obj]⟩
  | revoke _ c h k0 _ R _ =>
    exact (fresh_none I (fun z kz hz => ⟨z, kz, R.sub z kz hz, rfl⟩) ho hx hk).elim
  | exit p _ _ _ =>
    refine (fresh_none I (fun z kz hz => ?_) ho hx hk).elim
    rw [lookup_exit] at hz
    split at hz
    · cases hz
    · exact ⟨z, kz, hz, rfl⟩
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio | threadJoin | threadLeave | threadLeaveLeader =>
    exact (fresh_none I (fun z kz hz => ⟨z, kz, hz, rfl⟩) ho hx hk).elim
  | maskSet q m0 =>
    exact (fresh_none I (fun z kz hz => ⟨z, kz, by rw [lookup_maskSetPost] at hz; exact hz, rfl⟩)
      ho hx hk).elim

/-- So a new object has one holder. -/
theorem fresh_one_holder {P : Plat} {s s' : St} (I : Inv P s) (st : Step P s s') {o : ObjRef}
    (ho : s.created o = none) {p q : Pid} (hp : Holds s' p o) (hq : Holds s' q o) : p = q := by
  obtain ⟨h1, k1, e1, o1⟩ := hp
  obtain ⟨h2, k2, e2, o2⟩ := hq
  have := fresh_unique I st ho e1 e2 o1 o2
  cases this; rfl

/-- **Authority confinement with labels.** -/
theorem label_confinement {P : Plat} {L : Type} (plab : Pid → L) (lab : ObjRef → L)
    (pas : L → L → Prop) (hcl : ∀ a b e o, pas a e → pas b e → pas a o → pas b o)
    (hrefl : ∀ l, pas l l) {s s' : St} (J : IpcInv P s) (st : Step P s s')
    (hin : ∀ p o, Holds s p o → pas (plab p) (lab o))
    (hnew : ∀ p o, s.created o = none → Holds s' p o → lab o = plab p)
    {p : Pid} {o : ObjRef} (h : Holds s' p o) : pas (plab p) (lab o) := by
  cases hc : s.created o with
  | none => rw [hnew p o hc h]; exact hrefl _
  | some _ =>
    exact authority_confinement (fun p o => pas (plab p) (lab o))
      (fun c r e o h1 h2 h3 => hcl _ _ _ _ h1 h2 h3) hin J st (by rw [hc]; simp) h

/-- From any reachable state. -/
theorem label_confinement_reachable {P : Plat} {L : Type} (plab : Pid → L) (lab : ObjRef → L)
    (pas : L → L → Prop) (hcl : ∀ a b e o, pas a e → pas b e → pas a o → pas b o)
    (hrefl : ∀ l, pas l l) {s s' : St} (hr : Reachable P s) (st : Step P s s')
    (hin : ∀ p o, Holds s p o → pas (plab p) (lab o))
    (hnew : ∀ p o, s.created o = none → Holds s' p o → lab o = plab p)
    {p : Pid} {o : ObjRef} (h : Holds s' p o) : pas (plab p) (lab o) :=
  label_confinement plab lab pas hcl hrefl (ipcinv_reachable hr) st hin hnew h

end Formal.Cap
