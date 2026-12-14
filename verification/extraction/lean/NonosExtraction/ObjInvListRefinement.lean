/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The allocator invariant over the four vectors of `Objects`.**
`ObjInvL gen kind used free S` is `ObjInv` read on the lists alone, so
every extraction of `Objects` shares it. `inv_retire`: an index in use
marked unused keeps it. `inv_free`: an index in use marked unused, its
generation advanced by one below `2^48` and put on the free list,
keeps it too, for the same pairs `S`. `free_len`: the free list is no
longer than the vectors.
-/

import Aeneas
import Mathlib.Data.Finset.Card
open Aeneas Aeneas.Std

namespace NonosExtraction.ObjList

/-- `ObjInv` on the vectors of `Objects`. -/
structure ObjInvL (gen : List Std.U64) (kind : List Std.U8) (used : List Bool)
    (free : List Std.U32) (S : Nat → Nat → Prop) : Prop where
  glen : gen.length = used.length
  klen : kind.length = used.length
  room : used.length ≤ 65536
  gbound : ∀ (i : Nat) (x : Std.U64), gen[i]? = some x → x.val < 2 ^ 48
  fr : ∀ j ∈ free, used[j.val]? = some false
  nd : free.Nodup
  iss : ∀ (g i : Nat), S g i → ∃ x : Std.U64, gen[i]? = some x ∧ g ≤ x.val ∧
    (g = x.val → ∀ j ∈ free, j.val ≠ i)

theorem free_ne {used : List Bool} {free : List Std.U32} {i : Nat}
    (fr : ∀ j ∈ free, used[j.val]? = some false) (hu : used[i]? = some true) :
    ∀ j ∈ free, j.val ≠ i := by
  intro j hj e; have := fr j hj; rw [e, hu] at this; cases this

theorem free_len {gen : List Std.U64} {kind : List Std.U8} {used : List Bool}
    {free : List Std.U32} {S : Nat → Nat → Prop} (I : ObjInvL gen kind used free S) :
    free.length ≤ used.length := by
  have hnd : (free.map (·.val)).Nodup :=
    I.nd.map_on (fun a _ b _ e => UScalar.eq_of_val_eq e)
  have hsub : (free.map (·.val)).toFinset ⊆ Finset.range used.length := by
    intro k hk
    simp only [List.mem_toFinset, List.mem_map] at hk
    obtain ⟨j, hj, rfl⟩ := hk
    exact Finset.mem_range.mpr (List.getElem?_eq_some_iff.mp (I.fr j hj)).1
  have := Finset.card_le_card hsub
  rw [List.toFinset_card_of_nodup hnd, Finset.card_range, List.length_map] at this
  exact this

theorem inv_retire {gen : List Std.U64} {kind : List Std.U8} {used : List Bool}
    {free : List Std.U32} {S : Nat → Nat → Prop} {i : Nat}
    (I : ObjInvL gen kind used free S) (hu : used[i]? = some true) :
    ObjInvL gen kind (used.set i false) free S := by
  have hne := free_ne I.fr hu
  refine ⟨?_, ?_, ?_, I.gbound, ?_, I.nd, I.iss⟩
  · rw [List.length_set]; exact I.glen
  · rw [List.length_set]; exact I.klen
  · rw [List.length_set]; exact I.room
  · intro j hj
    rw [List.getElem?_set_ne (fun e => hne j hj e.symm)]; exact I.fr j hj

theorem inv_free {gen : List Std.U64} {kind : List Std.U8} {used : List Bool}
    {free : List Std.U32} {S : Nat → Nat → Prop} {i : Nat} {x y : Std.U64} {k : Std.U32}
    (I : ObjInvL gen kind used free S) (hu : used[i]? = some true)
    (hx : gen[i]? = some x) (hy : y.val = x.val + 1) (hb : y.val < 2 ^ 48) (hk : k.val = i) :
    ObjInvL (gen.set i y) kind (used.set i false) (free ++ [k]) S := by
  have hne := free_ne I.fr hu
  have hi : i < used.length := (List.getElem?_eq_some_iff.mp hu).1
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · rw [List.length_set, List.length_set]; exact I.glen
  · rw [List.length_set]; exact I.klen
  · rw [List.length_set]; exact I.room
  · intro q z hz
    by_cases e : q = i
    · subst e
      rw [List.getElem?_set_self (by rw [I.glen]; exact hi)] at hz; cases hz; exact hb
    · rw [List.getElem?_set_ne (Ne.symm e)] at hz; exact I.gbound q z hz
  · intro j hj
    rcases List.mem_append.mp hj with hj | hj
    · rw [List.getElem?_set_ne (fun e => hne j hj e.symm)]; exact I.fr j hj
    · simp only [List.mem_singleton] at hj; subst hj
      rw [hk, List.getElem?_set_self hi]
  · refine List.nodup_append.mpr ⟨I.nd, List.nodup_singleton k, ?_⟩
    intro a ha b hb' e
    simp only [List.mem_singleton] at hb'; subst hb'; subst e
    exact hne a ha hk
  · intro g q hS
    obtain ⟨z, hz, hle, hfz⟩ := I.iss g q hS
    by_cases e : q = i
    · subst e
      rw [hx] at hz; cases hz
      refine ⟨y, List.getElem?_set_self (by rw [I.glen]; exact hi), by omega, fun h => ?_⟩
      omega
    · refine ⟨z, by rw [List.getElem?_set_ne (Ne.symm e)]; exact hz, hle, fun h j hj => ?_⟩
      rcases List.mem_append.mp hj with hj | hj
      · exact hfz h j hj
      · simp only [List.mem_singleton] at hj; subst hj; rw [hk]; exact Ne.symm e

#print axioms free_len
#print axioms inv_retire
#print axioms inv_free

end NonosExtraction.ObjList
