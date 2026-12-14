/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Object ids, and the two ways `take` hands one out, on the vectors.**
An id is a generation and an index, `idOf g i = g * 2^16 + i`;
`idOf_inj`: distinct pairs below `2^16` give distinct ids. `inv_pop`:
taking the last free index `j` at its generation `x` hands out a pair
not handed out before and keeps `ObjInvL` with it added. `inv_new`: with
no free index, a new index at generation 0 does the same.
-/

import NonosExtraction.ObjInvListRefinement
open Aeneas Aeneas.Std

namespace NonosExtraction.ObjList

/-- The id of generation `g` at index `i`. -/
def idOf (g i : Nat) : Nat := g * 65536 + i

theorem cast_usize_u64 (x : Std.Usize) : (UScalar.cast .U64 x).val = x.val :=
  UScalar.cast_val_mod_pow_greater_numBits_eq _ _ (by
    simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*])

theorem cast_u32_usize (x : Std.U32) : (UScalar.cast .Usize x).val = x.val :=
  UScalar.cast_val_mod_pow_greater_numBits_eq _ _ (by
    simp only [UScalarTy.numBits]; cases System.Platform.numBits_eq <;> simp [*])

theorem idOf_inj {g i g' i' : Nat} (hi : i < 65536) (hi' : i' < 65536)
    (e : idOf g i = idOf g' i') : g = g' ∧ i = i' := by
  unfold idOf at e
  omega

theorem inv_pop {gen : List Std.U64} {kind kind' : List Std.U8} {used used' : List Bool}
    {free ys : List Std.U32} {S : Nat → Nat → Prop} {j : Std.U32} {x : Std.U64}
    (I : ObjInvL gen kind used free S) (hys : free = ys ++ [j]) (hx : gen[j.val]? = some x)
    (ek : kind'.length = kind.length) (eul : used'.length = used.length)
    (eu : ∀ q, q ≠ j.val → used'[q]? = used[q]?) :
    ¬ S x.val j.val ∧ ObjInvL gen kind' used' ys (fun g i => S g i ∨ (g = x.val ∧ i = j.val)) := by
  have hmem : j ∈ free := by rw [hys]; simp
  have hnd : (ys ++ [j]).Nodup := by rw [← hys]; exact I.nd
  have hjys : j ∉ ys := by
    intro h; rw [List.nodup_append] at hnd; exact hnd.2.2 j h j (by simp) rfl
  refine ⟨fun hS => ?_, ?_⟩
  · obtain ⟨x', hx', -, he⟩ := I.iss _ _ hS
    rw [hx] at hx'; cases hx'
    exact he rfl j hmem rfl
  · refine ⟨by rw [eul]; exact I.glen, by rw [ek, eul]; exact I.klen, by rw [eul]; exact I.room,
      I.gbound, ?_, (List.nodup_append.mp hnd).1, ?_⟩
    · intro k hk'
      have hkj : k.val ≠ j.val := fun e => hjys (by
        have : k = j := UScalar.eq_of_val_eq e
        rw [← this]; exact hk')
      rw [eu _ hkj]
      exact I.fr k (by rw [hys]; simp [hk'])
    · intro g' i' h'
      rcases h' with h' | ⟨rfl, rfl⟩
      · obtain ⟨x', hx', hle, he⟩ := I.iss _ _ h'
        exact ⟨x', hx', hle, fun e k hk' => he e k (by rw [hys]; simp [hk'])⟩
      · refine ⟨x, hx, le_refl _, fun _ k hk' e => hjys ?_⟩
        have : k = j := UScalar.eq_of_val_eq e
        rw [← this]; exact hk'

theorem inv_new {gen : List Std.U64} {kind kind' : List Std.U8} {used used' : List Bool}
    {free : List Std.U32} {S : Nat → Nat → Prop}
    (I : ObjInvL gen kind used free S) (hlt : used.length < 65536)
    (ek : kind'.length = used.length + 1) (eu : used'.length = used.length + 1) :
    ¬ S 0 used.length ∧
      ObjInvL (gen ++ [0#u64]) kind' used' [] (fun g i => S g i ∨ (g = 0 ∧ i = used.length)) := by
  have hg' : gen.length = used.length := I.glen
  have hgn : (gen ++ [0#u64])[used.length]? = some 0#u64 := by
    rw [List.getElem?_append_right (by omega)]; simp [hg']
  refine ⟨fun hS => ?_, ?_⟩
  · obtain ⟨x, hx, -⟩ := I.iss _ _ hS
    have := (List.getElem?_eq_some_iff.mp hx).1
    omega
  · refine ⟨by rw [eu]; simp [hg'], by rw [ek, eu], by rw [eu]; omega, ?_,
      fun k hk2 => by simp at hk2, by simp, ?_⟩
    · intro i x hx
      by_cases hi : i < gen.length
      · rw [List.getElem?_append_left hi] at hx; exact I.gbound _ _ hx
      · rw [List.getElem?_append_right (by omega)] at hx
        have : i - gen.length = 0 := by
          have := (List.getElem?_eq_some_iff.mp hx).1; simp at this; omega
        rw [this] at hx; simp at hx; rw [← hx]; simp
    · intro g' i' h'
      rcases h' with h' | ⟨rfl, rfl⟩
      · obtain ⟨x, hx, hle, -⟩ := I.iss _ _ h'
        refine ⟨x, ?_, hle, fun _ k hk2 => by simp at hk2⟩
        rw [List.getElem?_append_left (List.getElem?_eq_some_iff.mp hx).1]; exact hx
      · exact ⟨0#u64, hgn, le_refl _, fun _ k hk2 => by simp at hk2⟩

#print axioms idOf_inj
#print axioms inv_pop
#print axioms inv_new

end NonosExtraction.ObjList
