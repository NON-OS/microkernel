/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The two ways `take` hands out an id keep `ObjInv` (F-6, F-7).**
`inv_pop`: taking the last free index `j` at its generation `x` hands out
a pair not handed out before and keeps the invariant with it added.
`inv_new`: with no free index, a new index at generation 0 does the same.
Both are stated over the vectors, for the states `take_fresh` builds.
-/

import NonosExtraction.ObjectsInvRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

theorem inv_pop {o o' : capabilities.core.objects.Objects} {S : Nat → Nat → Prop}
    {ys : List Std.U32} {j : Std.U32} {x : Std.U64} (I : ObjInv o S)
    (hys : o.free.val = ys ++ [j]) (hx : o.gen.val[j.val]? = some x) (eg : o'.gen = o.gen)
    (ek : o'.kind.val.length = o.kind.val.length) (eul : o'.used.val.length = o.used.val.length)
    (eu : ∀ q, q ≠ j.val → o'.used.val[q]? = o.used.val[q]?) (ef : o'.free.val = ys) :
    ¬ S x.val j.val ∧ ObjInv o' (fun g i => S g i ∨ (g = x.val ∧ i = j.val)) := by
  have hmem : j ∈ o.free.val := by rw [hys]; simp
  have hnd : (ys ++ [j]).Nodup := by rw [← hys]; exact I.nd
  have hjys : j ∉ ys := by
    intro h; rw [List.nodup_append] at hnd; exact hnd.2.2 j h j (by simp) rfl
  refine ⟨fun hS => ?_, ?_⟩
  · obtain ⟨x', hx', -, he⟩ := I.iss _ _ hS
    rw [hx] at hx'; cases hx'
    exact he rfl j hmem rfl
  · refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
    · have := I.glen; simp only [alloc.vec.Vec.length] at this ⊢; rw [eg, eul]; exact this
    · have := I.klen; simp only [alloc.vec.Vec.length] at this ⊢; omega
    · have := I.room; simp only [alloc.vec.Vec.length] at this ⊢; omega
    · rw [eg]; exact I.gbound
    · intro k hk'
      rw [ef] at hk'
      have hkj : k.val ≠ j.val := fun e => hjys (by
        have : k = j := UScalar.eq_of_val_eq e
        rw [← this]; exact hk')
      rw [eu _ hkj]
      exact I.fr k (by rw [hys]; simp [hk'])
    · rw [ef]; exact (List.nodup_append.mp hnd).1
    · intro g' i' h'
      rw [eg, ef]
      rcases h' with h' | ⟨rfl, rfl⟩
      · obtain ⟨x', hx', hle, he⟩ := I.iss _ _ h'
        exact ⟨x', hx', hle, fun e k hk' => he e k (by rw [hys]; simp [hk'])⟩
      · refine ⟨x, hx, le_refl _, fun _ k hk' e => hjys ?_⟩
        have : k = j := UScalar.eq_of_val_eq e
        rw [← this]; exact hk'

theorem inv_new {o o' : capabilities.core.objects.Objects} {S : Nat → Nat → Prop}
    (I : ObjInv o S) (hlt : o.used.val.length < 65536)
    (eg : o'.gen.val = o.gen.val ++ [0#u64]) (ek : o'.kind.val.length = o.used.val.length + 1)
    (eu : o'.used.val.length = o.used.val.length + 1) (ef : o'.free.val = []) :
    ¬ S 0 o.used.val.length ∧ ObjInv o' (fun g i => S g i ∨ (g = 0 ∧ i = o.used.val.length)) := by
  have hg' : o.gen.val.length = o.used.val.length := I.glen
  have hgn : o'.gen.val[o.used.val.length]? = some 0#u64 := by
    rw [eg, List.getElem?_append_right (by omega)]; simp [hg']
  refine ⟨fun hS => ?_, ?_⟩
  · obtain ⟨x, hx, -⟩ := I.iss _ _ hS
    have := (List.getElem?_eq_some_iff.mp hx).1
    omega
  · refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
    · simp only [alloc.vec.Vec.length]; rw [eg, eu]; simp [hg']
    · simp only [alloc.vec.Vec.length]; rw [ek, eu]
    · simp only [alloc.vec.Vec.length]; rw [eu]; omega
    · intro i x hx
      rw [eg] at hx
      by_cases hi : i < o.gen.val.length
      · rw [List.getElem?_append_left hi] at hx; exact I.gbound _ _ hx
      · rw [List.getElem?_append_right (by omega)] at hx
        have : i - o.gen.val.length = 0 := by
          have := (List.getElem?_eq_some_iff.mp hx).1; simp at this; omega
        rw [this] at hx; simp at hx; rw [← hx]; simp
    · intro k hk2; simp [ef] at hk2
    · simp [ef]
    · intro g' i' h'
      rcases h' with h' | ⟨rfl, rfl⟩
      · obtain ⟨x, hx, hle, -⟩ := I.iss _ _ h'
        refine ⟨x, ?_, hle, fun _ k hk2 => by simp [ef] at hk2⟩
        rw [eg, List.getElem?_append_left (List.getElem?_eq_some_iff.mp hx).1]; exact hx
      · exact ⟨0#u64, hgn, le_refl _, fun _ k hk2 => by simp [ef] at hk2⟩

#print axioms inv_pop
#print axioms inv_new

end NonosExtraction.CapCoreView
