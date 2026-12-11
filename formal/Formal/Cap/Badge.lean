/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where a badge comes from, in every reachable state (DEPTH.md M1,
`ipc_badge_auth`).

`BadgeInv`: every derivation link points at a capability with the same badge
or with none. A copy and a transfer keep the badge, a mint is made only from
an unbadged capability, and a move, delete or revoke re-links a capability
only to an ancestor, which by the invariant also has its badge or none.

`ipc_badge_auth`: so walking up the derivation links of a badged capability
reaches, through capabilities with the same badge to the same object, one
whose parent is unbadged or that has no parent: the capability the badge was
minted on, or what is left of that chain after deletes. A client holding only
a badged capability cannot make a second badge from it. This is a theorem
about the specification; it reaches the running kernel through the M2
refinement.
-/

import Formal.Cap.Inv

namespace Formal.Cap

open St

/-- Every derivation link points at a capability with the same badge or none. -/
def BadgeInv (s : St) : Prop :=
  ∀ x k y, s.lookup x = some k → k.parent = some y →
    ∃ k', s.lookup y = some k' ∧ (k'.badge = k.badge ∨ k'.badge = 0)

theorem badge_init (P : Plat) : BadgeInv (init P) := by
  intro x k y h; rw [init_lookup] at h; cases h

/-- A step that only fills one empty slot. -/
private theorem badge_put {s s' : St} (B : BadgeInv s) (d : Slot)
    (kn : Cap) (hd : s.lookup d = none)
    (L : ∀ x, s'.lookup x = if x = d then some kn else s.lookup x)
    (hn : ∀ y, kn.parent = some y →
      ∃ k', s.lookup y = some k' ∧ (k'.badge = kn.badge ∨ k'.badge = 0)) :
    BadgeInv s' := by
  have keep : ∀ y k', s.lookup y = some k' → s'.lookup y = some k' := fun y k' h => by
    rw [L, if_neg (ne_of_lookup h hd)]; exact h
  intro x k y hx hp
  rw [L] at hx
  split at hx
  · cases hx
    obtain ⟨k', h1, h2⟩ := hn y hp
    exact ⟨k', keep y k' h1, h2⟩
  · obtain ⟨k', h1, h2⟩ := B x k y hx hp
    exact ⟨k', keep y k' h1, h2⟩

private theorem badge_same {s s' : St} (B : BadgeInv s) (L : ∀ x, s'.lookup x = s.lookup x) :
    BadgeInv s' := by
  intro x k y hx hp
  rw [L] at hx
  obtain ⟨k', h1, h2⟩ := B x k y hx hp
  exact ⟨k', by rw [L]; exact h1, h2⟩

private theorem badge_move {P : Plat} {s : St} {src dst : Slot} {k : Cap} (I : Inv P s)
    (B : BadgeInv s) (hk : s.lookup src = some k) (hd : s.lookup dst = none)
    (hmd : s.maskOf dst.pid ≠ none) (hms : s.maskOf src.pid ≠ none) :
    BadgeInv (movePost s src dst k) := by
  have L := lookup_move (k := k) hmd hms
  have hsd : src ≠ dst := ne_of_lookup hk hd
  -- a live slot other than `src` keeps the badge of its capability, re-linked
  have keep : ∀ y k', s.lookup y = some k' → y ≠ src →
      ∃ k'', (movePost s src dst k).lookup y = some k'' ∧ k''.badge = k'.badge := by
    intro y k' h hy
    refine ⟨reparent src (some dst) k', ?_, reparent_badge _ _ _⟩
    rw [L, if_neg (ne_of_lookup h hd), if_neg hy, h]; rfl
  have up : ∀ x0 k0 y, s.lookup x0 = some k0 → k0.parent = some y → y ≠ src →
      ∃ k', (movePost s src dst k).lookup y = some k' ∧ (k'.badge = k0.badge ∨ k'.badge = 0) := by
    intro x0 k0 y h hp hy
    obtain ⟨k', h1, h2⟩ := B x0 k0 y h hp
    obtain ⟨k'', h3, h4⟩ := keep y k' h1 hy
    exact ⟨k'', h3, by rw [h4]; exact h2⟩
  have notsrc : ∀ x0 k0, s.lookup x0 = some k0 → k0.parent ≠ some x0 := by
    intro x0 k0 h hp
    obtain ⟨k', h1, -, -, -, h4⟩ := I.link x0 k0 x0 h hp
    rw [h] at h1; cases h1; omega
  intro x k1 y hx hp
  rw [L] at hx
  split at hx
  · cases hx
    exact up src k y hk hp (fun e => by subst e; exact notsrc _ _ hk hp)
  · split at hx
    · cases hx
    · rename_i hxd hxs
      obtain ⟨k0, h0, he⟩ := bind_some_inv hx
      subst he
      by_cases hps : k0.parent = some src
      · rw [reparent_parent_hit hps] at hp
        cases hp
        obtain ⟨k', h1, h2⟩ := B x k0 src h0 hps
        rw [hk] at h1; cases h1
        exact ⟨k, by rw [L, if_pos rfl], by rw [reparent_badge]; exact h2⟩
      · rw [reparent_parent_miss hps] at hp
        obtain ⟨k', h1, h2⟩ := up x k0 y h0 hp (fun e => hps (by rw [hp, e]))
        exact ⟨k', h1, by rw [reparent_badge]; exact h2⟩

private theorem badge_delete {P : Plat} {s : St} {x0 : Slot} {k : Cap} (I : Inv P s)
    (B : BadgeInv s) (hk : s.lookup x0 = some k) (hm : s.maskOf x0.pid ≠ none) :
    BadgeInv (deletePost s x0 k) := by
  have L := lookup_delete (k := k) hm
  have keep : ∀ y k', s.lookup y = some k' → y ≠ x0 →
      ∃ k'', (deletePost s x0 k).lookup y = some k'' ∧ k''.badge = k'.badge := by
    intro y k' h hy
    refine ⟨reparent x0 k.parent k', ?_, reparent_badge _ _ _⟩
    rw [L, if_neg hy, h]; rfl
  have notself : ∀ z kz, s.lookup z = some kz → kz.parent ≠ some z := by
    intro z kz h hp
    obtain ⟨k', h1, -, -, -, h4⟩ := I.link z kz z h hp
    rw [h] at h1; cases h1; omega
  intro x k1 y hx hp
  rw [L] at hx
  split at hx
  · cases hx
  · obtain ⟨k0, h0, he⟩ := bind_some_inv hx
    subst he
    rw [reparent_badge]
    by_cases hps : k0.parent = some x0
    · rw [reparent_parent_hit hps] at hp
      obtain ⟨kx, h1, h2⟩ := B x k0 x0 h0 hps
      rw [hk] at h1; cases h1
      obtain ⟨ky, h3, h4⟩ := B x0 k y hk hp
      obtain ⟨k'', h5, h6⟩ := keep y ky h3 (fun e => by subst e; exact notself _ _ hk hp)
      refine ⟨k'', h5, ?_⟩
      rw [h6]
      rcases h2 with h2 | h2 <;> rcases h4 with h4 | h4
      · exact Or.inl (h4.trans h2)
      · exact Or.inr h4
      · exact Or.inr (h4.trans h2)
      · exact Or.inr h4
    · rw [reparent_parent_miss hps] at hp
      obtain ⟨ky, h3, h4⟩ := B x k0 y h0 hp
      obtain ⟨k'', h5, h6⟩ := keep y ky h3 (fun e => hps (by rw [hp, e]))
      exact ⟨k'', h5, by rw [h6]; exact h4⟩

private theorem badge_revoke {s s' : St} {a : Slot} (B : BadgeInv s) (R : RevokePost s s' a) :
    BadgeInv s' := by
  intro x k y hk hp
  obtain ⟨hk0, hnd⟩ := revoke_survivor R hk
  obtain ⟨k', h1, h2⟩ := B x k y hk0 hp
  have hy : ¬ Desc s y a := fun hd => hnd (Desc.trans hk0 hp hd)
  exact ⟨k', by rw [R.kept y hy]; exact h1, h2⟩

private theorem badge_exit {s : St} {p : Pid} (B : BadgeInv s)
    (hempty : ∀ h, s.lookup ⟨p, h⟩ = none) : BadgeInv (exitPost s p) := by
  intro x k y hx hp
  rw [lookup_exit] at hx
  split at hx
  · cases hx
  · obtain ⟨k', h1, h2⟩ := B x k y hx hp
    have hy : y.pid ≠ p := fun e => by
      have := hempty y.handle
      rw [show (⟨p, y.handle⟩ : Slot) = y from by rw [← e]] at this
      rw [this] at h1; cases h1
    exact ⟨k', by rw [lookup_exit, if_neg hy]; exact h1, h2⟩

private theorem lookup_of_mask_none {s : St} {x : Slot} (h : s.maskOf x.pid = none) :
    s.lookup x = none := by
  unfold St.maskOf at h; unfold St.lookup
  cases hp : s.procs x.pid with
  | none => rfl
  | some _ => rw [hp] at h; cases h

theorem badge_step {P : Plat} {s s' : St} (I : Inv P s) (B : BadgeInv s) (st : Step P s s') :
    BadgeInv s' := by
  cases st with
  | create c o kind r h ho _ hl =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    exact badge_put B _ _ he (lookup_create (by rw [hm]; simp)) (fun y hy => by simp [Cap.root] at hy)
  | memCreate c o r h fs ho hl =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    exact badge_put B _ _ he (fun x => lookup_create (s := s) (by rw [hm]; simp) x)
      (fun y hy => by simp [Cap.root] at hy)
  | copy c hs k hd r hk hr hl =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    exact badge_put B _ _ he (lookup_derive (by rw [hm]; simp))
      (fun y hy => by simp at hy; subst hy; exact ⟨k, hk, Or.inl rfl⟩)
  | mint c hs k hd r b hk hr _ h0 hl =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    exact badge_put B _ _ he (lookup_derive (by rw [hm]; simp))
      (fun y hy => by simp at hy; subst hy; exact ⟨k, hk, Or.inr h0⟩)
  | transfer c he ke hs k dst hr _ _ _ _ _ hk hl =>
    obtain ⟨m, hm, _, _, hdn, _⟩ := hl
    exact badge_put B _ _ hdn (lookup_derive (by rw [hm]; simp))
      (fun y hy => by simp at hy; subst hy; exact ⟨k, hk, Or.inl rfl⟩)
  | move c hs k hd hk hl =>
    obtain ⟨m, hm, _, _, he, _⟩ := hl
    exact badge_move I B hk he (by rw [hm]; simp) (maskOf_of_lookup hk)
  | delete c h k hk => exact badge_delete I B hk (maskOf_of_lookup hk)
  | revoke _ c h k _ R => exact badge_revoke B R
  | spawn c m child verified o r h hm _ hch ho _ _ he _ =>
    have hne : c ≠ child := by intro e; subst e; have h2 := hch.2; rw [hm] at h2; cases h2
    refine badge_put B ⟨c, h⟩ (Cap.root o .process r s.clock) he (fun x => ?_)
      (fun y hy => by simp [Cap.root] at hy)
    rw [lookup_spawn (by rw [hm]; simp) hne]
    by_cases h1 : x = ⟨c, h⟩
    · simp [h1]
    · by_cases h2 : x.pid = child
      · simp [h1, h2, lookup_of_mask_none (s := s) (x := x) (by rw [h2]; exact hch.2)]
      · simp [h1, h2]
  | exit p _ hempty => exact badge_exit B hempty
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio | threadJoin | threadLeave | threadLeaveLeader => exact badge_same B (fun x => rfl)
  | maskSet q m0 => exact badge_same B (fun x => lookup_maskSetPost s q m0 x)

theorem badge_reachable {P : Plat} {s : St} (h : Reachable P s) : BadgeInv s := by
  induction h with
  | boot => exact badge_init P
  | step hr st ih => exact badge_step (inv_reachable hr) ih st

/-- From `x`, the derivation links reach, through capabilities to the same
    object with the same badge, one whose parent is unbadged or absent. -/
theorem badge_root {P : Plat} {s : St} (I : Inv P s) (B : BadgeInv s) :
    ∀ n x k, k.born = n → s.lookup x = some k →
      ∃ a ka, (Desc s x a ∨ a = x) ∧ s.lookup a = some ka ∧ ka.obj = k.obj ∧
        ka.badge = k.badge ∧
        (ka.parent = none ∨ ∃ p kp, ka.parent = some p ∧ s.lookup p = some kp ∧ kp.badge = 0) := by
  intro n
  induction n using Nat.strongRecOn with
  | _ n ih =>
    intro x k hn hk
    cases hp : k.parent with
    | none => exact ⟨x, k, Or.inr rfl, hk, rfl, rfl, Or.inl hp⟩
    | some y =>
      obtain ⟨ky, hky, hb⟩ := B x k y hk hp
      rcases hb with hb | hb
      · obtain ⟨ky', hky', ho, -, -, hlt⟩ := I.link x k y hk hp
        rw [hky] at hky'; cases hky'
        obtain ⟨a, ka, hd, ha, hao, hab, hroot⟩ := ih ky.born (by omega) y ky rfl hky
        refine ⟨a, ka, Or.inl ?_, ha, hao.trans ho, hab.trans hb, hroot⟩
        rcases hd with hd | hd
        · exact Desc.trans hk hp hd
        · subst hd; exact Desc.child hk hp
      · exact ⟨x, k, Or.inr rfl, hk, rfl, rfl, Or.inr ⟨y, ky, hp, hky, hb⟩⟩

/-- **`ipc_badge_auth`.** In a reachable state, a badged endpoint or
    notification capability descends, through capabilities to the same object
    with the same badge, from one whose parent is unbadged or absent. -/
theorem ipc_badge_auth {P : Plat} {s : St} (hr : Reachable P s) {x : Slot} {k : Cap}
    (hk : s.lookup x = some k) (_hb : k.badge ≠ 0)
    (_hkind : k.kind = .endpoint ∨ k.kind = .notification) :
    ∃ a ka, (Desc s x a ∨ a = x) ∧ s.lookup a = some ka ∧ ka.obj = k.obj ∧ ka.badge = k.badge ∧
      (ka.parent = none ∨ ∃ p kp, ka.parent = some p ∧ s.lookup p = some kp ∧ kp.badge = 0) :=
  badge_root (inv_reachable hr) (badge_reachable hr) k.born x k rfl hk

end Formal.Cap
