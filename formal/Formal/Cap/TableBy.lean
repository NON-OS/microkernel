/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Locality of capability tables with the actor named (proof target F2).

`table_by`: a step taken by process `a` that changes a slot of process `q`
was taken while `a` had a running thread, and `a` is `q` or held a capability
to an object `q` also held. `table_locality` is this with the actor shown to
exist.
-/

import Formal.Cap.TableFrame
import Formal.Cap.Actor

namespace Formal.Cap

open St

theorem table_by {P : Plat} {s s' : St} (I : Inv P s) (J : IpcInv P s)
    {st : Step P s s'} {a : Pid} (hb : StepBy st a) {q : Pid} (hc : TableChanged s s' q) :
    Acts s a ∧ (a = q ∨ Shares s a q) := by
  cases hb with
  | @create a o' kind r h _ _ hl hrun _ =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨hrun, Or.inl (put_owner (lookup_create (by rw [hm]; simp)) hc)⟩
  | @memCreate a o' r h fs _ hl _ hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨hrun, Or.inl (put_owner (fun x => lookup_create (s := s) (by rw [hm]; simp) x) hc)⟩
  | @copy a hs k hd r _ _ hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨hrun, Or.inl (put_owner (lookup_derive (by rw [hm]; simp)) hc)⟩
  | @mint a hs k hd r b _ _ _ _ hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    exact ⟨hrun, Or.inl (put_owner (lookup_derive (by rw [hm]; simp)) hc)⟩
  | @transfer a he ke hs k dst hr hke _ _ _ hrecv _ hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    have hd := put_owner (lookup_derive (by rw [hm]; simp)) hc
    obtain ⟨t, hb, hsp⟩ := hrecv
    obtain ⟨k', h1, h2, -⟩ := J.recvAuth t _ _ hb
    rw [hsp, hd] at h1
    exact ⟨hrun, Or.inr ⟨ke.obj, ⟨he, ke, hke, rfl⟩, ⟨hr, k', h1, h2⟩⟩⟩
  | @move a hs k hd hk hl hrun =>
    obtain ⟨m, hm, _, _, _, _⟩ := hl
    have L := lookup_move (k := k) (by rw [hm]; simp) (maskOf_of_lookup hk)
    refine ⟨hrun, ?_⟩
    by_cases hq : a = q
    · exact Or.inl hq
    obtain ⟨h, hne⟩ := hc
    have e1 : (⟨q, h⟩ : Slot) ≠ ⟨a, hd⟩ := fun e => hq (congrArg Slot.pid e).symm
    have e2 : (⟨q, h⟩ : Slot) ≠ ⟨a, hs⟩ := fun e => hq (congrArg Slot.pid e).symm
    rw [L, if_neg e1, if_neg e2] at hne
    exact Or.inr (relink_shares I hk rfl hne)
  | @delete a h0 k hk hrun =>
    have L := lookup_delete (k := k) (maskOf_of_lookup hk)
    refine ⟨hrun, ?_⟩
    by_cases hq : a = q
    · exact Or.inl hq
    obtain ⟨h, hne⟩ := hc
    have e1 : (⟨q, h⟩ : Slot) ≠ ⟨a, h0⟩ := fun e => hq (congrArg Slot.pid e).symm
    rw [L, if_neg e1] at hne
    exact Or.inr (relink_shares I hk rfl hne)
  | @revoke _ a h0 k hk R hrun =>
    refine ⟨hrun, ?_⟩
    by_cases hq : a = q
    · exact Or.inl hq
    obtain ⟨h, hne⟩ := hc
    by_cases hd : Desc s ⟨q, h⟩ ⟨a, h0⟩
    · rw [R.cleared _ hd] at hne
      cases h1 : s.lookup ⟨q, h⟩ with
      | none => rw [h1] at hne; exact absurd rfl hne
      | some k1 =>
        obtain ⟨ka, h3, h4⟩ := desc_obj I hd k1 h1
        rw [hk] at h3; cases h3
        exact Or.inr ⟨k.obj, ⟨h0, k, hk, rfl⟩, ⟨h, k1, h1, h4.symm⟩⟩
    · exact absurd (R.kept _ hd).symm hne
  | @spawn a m child verified o' r h0 hm _ hch _ _ _ _ _ hrun =>
    have hne : a ≠ child := by intro e; subst e; have h2 := hch.2; rw [hm] at h2; cases h2
    refine ⟨hrun, Or.inl ?_⟩
    apply Classical.byContradiction; intro hq
    obtain ⟨h, hx⟩ := hc
    rw [lookup_spawn (by rw [hm]; simp) hne] at hx
    have e1 : (⟨q, h⟩ : Slot) ≠ ⟨a, h0⟩ := fun e => hq (congrArg Slot.pid e).symm
    rw [if_neg e1] at hx
    split at hx
    · rename_i hp
      apply hx; unfold St.lookup
      have h2 := hch.2; unfold St.maskOf at h2
      cases hp' : s.procs q with
      | none => rfl
      | some _ => subst hp; rw [hp'] at h2; cases h2
    · exact hx rfl
  | @exit p _ hempty _ =>
    exfalso
    obtain ⟨h, hne⟩ := hc
    apply hne
    rw [lookup_exit]
    split
    · rename_i hx; simp only at hx; subst hx; exact hempty h
    · rfl
  | send | sendBlock | recv | recvBlock | reply | signal | wait | asMap | asUnmap | memSeal
    | setPrio | threadJoin | threadLeave | threadLeaveLeader =>
    exact (same_tables (fun x => rfl) hc).elim
  | @maskSet _ m0 => exact (same_tables (fun x => lookup_maskSetPost s a m0 x) hc).elim

end Formal.Cap
