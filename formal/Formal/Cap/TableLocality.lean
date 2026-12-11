/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

`table_locality` and `isolated_tables`, over the helpers of
`Formal.Cap.TableFrame`.
-/

import Formal.Cap.TableFrame

namespace Formal.Cap

open St

/-- **Locality of capability tables.** A step changes a slot of `q` only when
    a process acting in it is `q` or shares an object with `q`. -/
theorem table_locality {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (st : Step P s s') {q : Pid} (hc : TableChanged s s' q) :
    ∃ c, Acts s c ∧ (c = q ∨ Shares s c q) := by
  cases st with
  | create c o' kind r h _ _ hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨c, hrun, Or.inl (put_owner (lookup_create (by rw [hm]; simp)) hc)⟩
  | memCreate c o' r h fs _ hl _ hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨c, hrun, Or.inl (put_owner (fun x => lookup_create (s := s) (by rw [hm]; simp) x) hc)⟩
  | copy c hs k hd r _ _ hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨c, hrun, Or.inl (put_owner (lookup_derive (by rw [hm]; simp)) hc)⟩
  | mint c hs k hd r b _ _ _ _ hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨c, hrun, Or.inl (put_owner (lookup_derive (by rw [hm]; simp)) hc)⟩
  | transfer c he ke hs k dst hr hke _ _ _ hrecv _ hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    have hd := put_owner (lookup_derive (by rw [hm]; simp)) hc
    obtain ⟨t, hb, hsp⟩ := hrecv
    obtain ⟨k', h1, h2, -⟩ := J.recvAuth t _ _ hb
    rw [hsp, hd] at h1
    exact ⟨c, hrun, Or.inr ⟨ke.obj, ⟨he, ke, hke, rfl⟩, ⟨hr, k', h1, h2⟩⟩⟩
  | move c hs k hd hk hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    have L := lookup_move (k := k) (by rw [hm]; simp) (maskOf_of_lookup hk)
    refine ⟨c, hrun, ?_⟩
    by_cases hq : c = q
    · exact Or.inl hq
    obtain ⟨h, hne⟩ := hc
    have e1 : (⟨q, h⟩ : Slot) ≠ ⟨c, hd⟩ := fun e => hq (congrArg Slot.pid e).symm
    have e2 : (⟨q, h⟩ : Slot) ≠ ⟨c, hs⟩ := fun e => hq (congrArg Slot.pid e).symm
    rw [L, if_neg e1, if_neg e2] at hne
    exact Or.inr (relink_shares I hk rfl hne)
  | delete c h0 k hk hrun =>
    have L := lookup_delete (k := k) (maskOf_of_lookup hk)
    refine ⟨c, hrun, ?_⟩
    by_cases hq : c = q
    · exact Or.inl hq
    obtain ⟨h, hne⟩ := hc
    have e1 : (⟨q, h⟩ : Slot) ≠ ⟨c, h0⟩ := fun e => hq (congrArg Slot.pid e).symm
    rw [L, if_neg e1] at hne
    exact Or.inr (relink_shares I hk rfl hne)
  | revoke _ c h0 k hk R hrun =>
    refine ⟨c, hrun, ?_⟩
    by_cases hq : c = q
    · exact Or.inl hq
    obtain ⟨h, hne⟩ := hc
    by_cases hd : Desc s ⟨q, h⟩ ⟨c, h0⟩
    · rw [R.cleared _ hd] at hne
      cases h1 : s.lookup ⟨q, h⟩ with
      | none => rw [h1] at hne; exact absurd rfl hne
      | some k1 =>
        obtain ⟨ka, h3, h4⟩ := desc_obj I hd k1 h1
        rw [hk] at h3; cases h3
        exact Or.inr ⟨k.obj, ⟨h0, k, hk, rfl⟩, ⟨h, k1, h1, h4.symm⟩⟩
    · exact absurd (R.kept _ hd).symm hne
  | spawn c m child verified o' r h0 hm _ hch _ _ _ _ _ hrun =>
    have hne : c ≠ child := by intro e; subst e; have h2 := hch.2; rw [hm] at h2; cases h2
    refine ⟨c, hrun, Or.inl ?_⟩
    apply Classical.byContradiction; intro hq
    obtain ⟨h, hx⟩ := hc
    rw [lookup_spawn (by rw [hm]; simp) hne] at hx
    have e1 : (⟨q, h⟩ : Slot) ≠ ⟨c, h0⟩ := fun e => hq (congrArg Slot.pid e).symm
    rw [if_neg e1] at hx
    split at hx
    · rename_i hp
      apply hx; unfold St.lookup
      have h2 := hch.2; unfold St.maskOf at h2
      cases hp' : s.procs q with
      | none => rfl
      | some _ => subst hp; rw [hp'] at h2; cases h2
    · exact hx rfl
  | exit p _ hempty _ =>
    exfalso
    obtain ⟨h, hne⟩ := hc
    apply hne
    rw [lookup_exit]
    split
    · rename_i hx; simp only at hx; subst hx; exact hempty h
    · rfl
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio | threadJoin | threadLeave | threadLeaveLeader => exact (same_tables (fun x => rfl) hc).elim
  | maskSet q0 m0 => exact (same_tables (fun x => lookup_maskSetPost s q0 m0 x) hc).elim

/-- **Isolated tables.** If no process acting outside `D` shares an object
    with a member of `D`, a step by an outsider leaves every table of `D`. -/
theorem isolated_tables {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    (st : Step P s s') (D : Pid → Prop)
    (hout : ∀ c, Acts s c → ¬ D c) (hiso : ∀ c q, Acts s c → D q → ¬ Shares s c q)
    {q : Pid} (hq : D q) (h : Handle) : s'.lookup ⟨q, h⟩ = s.lookup ⟨q, h⟩ := by
  apply Classical.byContradiction; intro hne
  obtain ⟨c, hrun, hcq⟩ := table_locality I J st ⟨h, fun e => hne e.symm⟩
  rcases hcq with e | sh
  · subst e; exact hout c hrun hq
  · exact hiso c q hrun hq sh

end Formal.Cap
