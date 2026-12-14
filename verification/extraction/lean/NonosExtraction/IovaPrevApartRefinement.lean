/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The merge below a given back range leaves the holes apart**, on the
second merge block of `give_back` in
`src/hardware/broker/confine/iova_holes.rs`. `prev_apart`: when the holes
are apart and end below `next`, the range `[iova, e)` holds no hole
address and ends below `next`, the index `i` splits the holes by start at
`iova`, and the list given to the block is the holes before `i`, the range
`(iova, hi)`, then what is left after the merge above, the block returns
`next` with holes that are apart and end below `next`.
-/

import NonosExtraction.IovaMergePrevRefinement
import NonosExtraction.RunApartPlaceRefinement
import NonosExtraction.RunApartShapeRefinement
open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_iova_holes
namespace NonosExtraction.IovaHoles

theorem prev_apart (next iova e : Std.U64) (i : Std.Usize) (h2 : alloc.vec.Vec (Std.U64 × Std.U64))
    (L B0 : List Run) (hi2 : Std.U64) (hA : Apart L) (hbelow : ∀ h ∈ L, h.2.val < next.val)
    (hie : iova.val < e.val) (hen : e.val < next.val)
    (hfree : ∀ a, iova.val ≤ a → a < e.val → ¬ Cov L a)
    (hpa : ∀ x ∈ L.take i.val, x.1.val < iova.val) (hpb : ∀ y ∈ L.drop i.val, iova.val ≤ y.1.val)
    (hk : (L.take i.val).length = i.val) (hv2 : h2.val = L.take i.val ++ (iova, hi2) :: B0)
    (hright : (B0 = L.drop i.val ∧ hi2 = e ∧ ∀ n, (L.drop i.val).head? = some n → n.1 ≠ e) ∨
      (∃ n, L.drop i.val = n :: B0 ∧ n.1 = e ∧ hi2 = n.2)) :
    (if i > 0#usize then do
        let i2 ← i - 1#usize
        let (_, i3) ← alloc.vec.Vec.index (core.slice.index.SliceIndexUsizeSlice (Std.U64 × Std.U64)) h2 i2
        if i3 = iova then do
            let ((_, i4), holes3) ← alloc.vec.Vec.remove Global h2 i
            let ((i5, _), index_mut_back) ←
              alloc.vec.Vec.index_mut (core.slice.index.SliceIndexUsizeSlice (Std.U64 × Std.U64)) holes3 i2
            ok (next, index_mut_back (i5, i4))
          else ok (next, h2)
      else ok (next, h2)) ⦃ r => r.1 = next ∧ Apart r.2.val ∧ ∀ h ∈ r.2.val, h.2.val < next.val ⦄ := by
  have hWL : Wf L := fun h hh => Nat.le_of_lt (hA.1 h hh)
  have hihi : iova.val ≤ hi2.val := by
    rcases hright with ⟨-, rfl, -⟩ | ⟨n, hn, hn1, rfl⟩
    · omega
    · have := hA.1 n (List.mem_of_mem_drop (hn ▸ List.mem_cons_self)); rw [hn1] at this; omega
  have hW : Wf h2.val := by
    rw [hv2]; intro x hx
    rcases List.mem_append.1 hx with hx | hx
    · exact hWL x (List.mem_of_mem_take hx)
    · rcases List.mem_cons.1 hx with rfl | hx
      · exact hihi
      · rcases hright with ⟨rfl, -, -⟩ | ⟨n, hn, -, -⟩
        · exact hWL x (List.mem_of_mem_drop hx)
        · exact hWL x (List.mem_of_mem_drop (hn ▸ List.mem_cons_of_mem _ hx))
  have hlt : i.val < h2.val.length := by rw [hv2]; simp [hk]
  have hs : (h2.val[i.val]'hlt).1 = iova := by
    simp only [hv2]; rw [List.getElem_append_right (by omega)]; simp [hk]
  apply WP.spec_mono (merge_prev_spec next iova i h2 (Cov h2.val) hW (fun _ => Iff.rfl) hlt hs)
  rintro r ⟨h1, -, -, hsh⟩
  obtain ⟨A0, lo, hv3, hleft⟩ := prev_shape (L.take i.val) B0 h2.val r.2.val i.val iova hi2 hk hv2
    (hsh.imp_right fun h => ⟨h.1, congrArg Subtype.val h.2⟩)
  refine ⟨h1, ?_, ?_⟩
  · rw [hv3]; exact apart_place L i.val iova e hA hie hpa hpb hfree A0 B0 lo hi2 hleft hright
  · have hl : A0 = L.take i.val ∨ ∃ p, L.take i.val = A0 ++ [p] := by
      rcases hleft with ⟨h, -⟩ | ⟨p, h, -⟩
      · exact Or.inl h
      · exact Or.inr ⟨p, h⟩
    have hr : (B0 = L.drop i.val ∧ hi2 = e) ∨ (∃ n, L.drop i.val = n :: B0 ∧ hi2 = n.2) := by
      rcases hright with ⟨h, h', -⟩ | ⟨n, h, -, h'⟩
      · exact Or.inl ⟨h, h'⟩
      · exact Or.inr ⟨n, h, h'⟩
    have hle := place_below L i.val e (next.val - 1) (fun h hh => by have := hbelow h hh; omega)
      (by omega) A0 B0 lo hi2 hl hr
    intro h hh; rw [hv3] at hh; have := hle h hh; omega

#print axioms prev_apart

end NonosExtraction.IovaHoles
