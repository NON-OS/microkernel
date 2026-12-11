/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Integrity over capability slots (M3, first part), on the capability core
specification.

`SlotChanged s s' o`: some slot whose contents differ between `s` and `s'`
held, before or after, a capability to `o`.

- `slot_integrity`: when a step changes a slot naming an object that existed
  before it, some running process held a capability to that object before the
  step. A copy, mint or transfer writes a capability derived from one the
  caller holds; a move or delete touches the caller capability and the
  capabilities derived from it, which name the same object; a revoke clears
  only capabilities derived from those of the caller.
- `slot_integrity_policy`: so a policy containing the authority graph allows
  every such change.

Open (proof target F2): mappings, notification words and thread levels as
changed objects, and the acting process named per call rather than shown to
exist. Like `authority_confinement`, objects a step creates are left to the
labelled policy. It is a theorem about the specification; it reaches the
running kernel through the M2 refinement.
-/

import Formal.Cap.Confine

namespace Formal.Cap

open St

/-- A slot that differs between `s` and `s'` held a capability to `o`. -/
def SlotChanged (s s' : St) (o : ObjRef) : Prop :=
  ∃ x, s.lookup x ≠ s'.lookup x ∧
    ((∃ k, s.lookup x = some k ∧ k.obj = o) ∨ (∃ k, s'.lookup x = some k ∧ k.obj = o))

/-- A descendant names the same object as its ancestor. -/
theorem desc_obj {P : Plat} {s : St} (I : Inv P s) {x a : Slot} (hd : Desc s x a) :
    ∀ k, s.lookup x = some k → ∃ ka, s.lookup a = some ka ∧ ka.obj = k.obj := by
  induction hd with
  | child hx hp =>
    intro k hk
    rw [hx] at hk; cases hk
    obtain ⟨k', h1, h2, -⟩ := I.link _ _ _ hx hp
    exact ⟨k', h1, h2⟩
  | trans hx hp _ ih =>
    intro k hk
    rw [hx] at hk; cases hk
    obtain ⟨k', h1, h2, -⟩ := I.link _ _ _ hx hp
    obtain ⟨ka, h3, h4⟩ := ih k' h1
    exact ⟨ka, h3, h4.trans h2⟩

private theorem changed_put {s s' : St} {d : Slot} {kn : Cap} (hd : s.lookup d = none)
    (L : ∀ x, s'.lookup x = if x = d then some kn else s.lookup x) {o : ObjRef}
    (h : SlotChanged s s' o) : kn.obj = o := by
  obtain ⟨x, hne, hk⟩ := h
  by_cases hx : x = d
  · subst hx
    rw [L, if_pos rfl] at hk
    rcases hk with ⟨k, hk, _⟩ | ⟨k, hk, ho⟩
    · rw [hd] at hk; cases hk
    · cases hk; exact ho
  · rw [L, if_neg hx] at hne; exact absurd rfl hne

private theorem changed_same {s s' : St} (L : ∀ x, s'.lookup x = s.lookup x) {o : ObjRef}
    (h : SlotChanged s s' o) : False := by
  obtain ⟨x, hne, -⟩ := h
  exact hne (L x).symm

/-- A slot re-linked away from `x0` held a capability to `x0` object. -/
private theorem changed_relink {P : Plat} {s s' : St} (I : Inv P s) {x0 : Slot} {k : Cap}
    (hk : s.lookup x0 = some k) (np : Option Slot)
    {x : Slot} (L : s'.lookup x = s.lookup x ∨
      s'.lookup x = (s.lookup x).bind (fun c => some (reparent x0 np c)))
    {o : ObjRef} (hne : s.lookup x ≠ s'.lookup x)
    (hk' : (∃ k, s.lookup x = some k ∧ k.obj = o) ∨ (∃ k, s'.lookup x = some k ∧ k.obj = o)) :
    k.obj = o := by
  rcases L with e | e
  · exact absurd e.symm hne
  cases h0 : s.lookup x with
  | none => rw [e, h0] at hne; exact absurd rfl hne
  | some k0 =>
    rw [e, h0] at hne
    by_cases hp : k0.parent = some x0
    · obtain ⟨k', h1, h2, -⟩ := I.link x k0 x0 h0 hp
      rw [hk] at h1; cases h1
      rw [h2]
      rcases hk' with ⟨k1, h3, h4⟩ | ⟨k1, h3, h4⟩
      · rw [h0] at h3; cases h3; exact h4
      · rw [e, h0] at h3; cases h3; rw [reparent_obj] at h4; exact h4
    · exact absurd (by simp [reparent, hp]) hne

private theorem lookup_none_of_mask {s : St} {x : Slot} (h : s.maskOf x.pid = none) :
    s.lookup x = none := by
  unfold St.maskOf at h; unfold St.lookup
  cases hp : s.procs x.pid with
  | none => rfl
  | some _ => rw [hp] at h; cases h

/-- **Integrity over capability slots.** A step that changes a slot naming an
    object that existed before it was made possible by a running process
    holding a capability to that object. -/
theorem slot_integrity {P : Plat} {s s' : St} (I : Inv P s) (st : Step P s s') {o : ObjRef}
    (hold : s.created o ≠ none) (hc : SlotChanged s s' o) :
    ∃ c, s.ipc.th c = .running ∧ Holds s c o := by
  cases st with
  | create c o' kind r h ho _ hl _ =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (lookup_create (by rw [hm]; simp)) hc
    simp only [Cap.root] at this; subst this; exact absurd ho hold
  | memCreate c o' r h fs ho hl _ _ =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (fun x => lookup_create (s := s) (by rw [hm]; simp) x) hc
    simp only [Cap.root] at this; subst this; exact absurd ho hold
  | copy c hs k hd r hk _ hl hrun =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (lookup_derive (by rw [hm]; simp)) hc
    exact ⟨c, hrun, hs, k, hk, this⟩
  | mint c hs k hd r b hk _ _ _ hl hrun =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have := changed_put he (lookup_derive (by rw [hm]; simp)) hc
    exact ⟨c, hrun, hs, k, hk, this⟩
  | transfer c he ke hs k dst hr _ _ _ _ _ hk hl hrun =>
    obtain ⟨m, hm, _, _, hdn, _⟩ := hl
    have := changed_put hdn (lookup_derive (by rw [hm]; simp)) hc
    exact ⟨c, hrun, hs, k, hk, this⟩
  | move c hs k hd hk hl hrun =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    have L := lookup_move (k := k) (by rw [hm]; simp) (maskOf_of_lookup hk)
    refine ⟨c, hrun, hs, k, hk, ?_⟩
    obtain ⟨x, hne, hk'⟩ := hc
    by_cases hxd : x = ⟨c, hd⟩
    · subst hxd
      rw [L, if_pos rfl] at hk'
      rcases hk' with ⟨k1, h1, _⟩ | ⟨k1, h1, h2⟩
      · rw [he] at h1; cases h1
      · cases h1; exact h2
    · by_cases hxs : x = ⟨c, hs⟩
      · subst hxs
        rw [L, if_neg hxd, if_pos rfl] at hk'
        rcases hk' with ⟨k1, h1, h2⟩ | ⟨k1, h1, _⟩
        · rw [hk] at h1; cases h1; exact h2
        · cases h1
      · exact changed_relink I hk _ (Or.inr (by rw [L, if_neg hxd, if_neg hxs])) hne hk'
  | delete c h k hk hrun =>
    have L := lookup_delete (k := k) (maskOf_of_lookup hk)
    refine ⟨c, hrun, h, k, hk, ?_⟩
    obtain ⟨x, hne, hk'⟩ := hc
    by_cases hx : x = ⟨c, h⟩
    · subst hx
      rw [L, if_pos rfl] at hk'
      rcases hk' with ⟨k1, h1, h2⟩ | ⟨k1, h1, _⟩
      · rw [hk] at h1; cases h1; exact h2
      · cases h1
    · exact changed_relink I hk _ (Or.inr (by rw [L, if_neg hx])) hne hk'
  | revoke _ c h k hk R hrun =>
    refine ⟨c, hrun, h, k, hk, ?_⟩
    obtain ⟨x, hne, hk'⟩ := hc
    by_cases hd : Desc s x ⟨c, h⟩
    · have hcl := R.cleared x hd
      rcases hk' with ⟨k1, h1, h2⟩ | ⟨k1, h1, _⟩
      · obtain ⟨ka, h3, h4⟩ := desc_obj I hd k1 h1
        rw [hk] at h3; cases h3; rw [h4]; exact h2
      · rw [hcl] at h1; cases h1
    · exact absurd (R.kept x hd).symm hne
  | spawn c m child verified o' r h hm _ hch ho _ _ he _ _ =>
    have hne : c ≠ child := by intro e; subst e; rw [hm] at hch; cases hch
    have := changed_put (kn := Cap.root o' .process r s.clock) he (fun x => by
      rw [lookup_spawn (by rw [hm]; simp) hne]
      by_cases h1 : x = ⟨c, h⟩
      · simp [h1]
      · by_cases h2 : x.pid = child
        · simp [h1, h2, lookup_none_of_mask (s := s) (x := x) (by rw [h2]; exact hch)]
        · simp [h1, h2]) hc
    simp only [Cap.root] at this; subst this; exact absurd ho hold
  | exit p _ hempty _ =>
    exfalso
    obtain ⟨x, hne, -⟩ := hc
    apply hne
    rw [lookup_exit]
    split
    · rename_i hx
      have := hempty x.handle
      rw [show (⟨p, x.handle⟩ : Slot) = x from by rw [← hx]] at this
      exact this
    · rfl
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio => exact (changed_same (fun x => rfl) hc).elim

/-- Every change to a slot naming an existing object is allowed by any policy
    that contains the authority graph. -/
theorem slot_integrity_policy {P : Plat} {s s' : St} (hr : Reachable P s)
    (pas : Pid → ObjRef → Prop) (hin : ∀ p o, Holds s p o → pas p o) (st : Step P s s')
    {o : ObjRef} (hold : s.created o ≠ none) (hc : SlotChanged s s' o) :
    ∃ c, s.ipc.th c = .running ∧ pas c o := by
  obtain ⟨c, h1, h2⟩ := slot_integrity (inv_reachable hr) st hold hc
  exact ⟨c, h1, hin c o h2⟩

end Formal.Cap
