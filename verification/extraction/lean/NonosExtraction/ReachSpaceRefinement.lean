/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Reach and reset add only `NO_TABLE` space slots.** `reach_space` and
`reset_space`: `Ipc::reach` and `Ipc::reset` (src/capabilities/core/ipc/
types.rs), as Aeneas extracted them, keep every space slot they leave and
write `NO_TABLE` in every slot they add, whatever the lengths of the
vectors (`vresize_sub`).
-/
import NonosExtraction.SpaceMemberRefinement
import NonosExtraction.CapCoreAbandonRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem resize_sub {α : Type} (l : List α) (n : Nat) (x y : α) (q : Nat)
    (h : (l.resize n x)[q]? = some y) : y = x ∨ l[q]? = some y := by
  unfold List.resize at h
  simp only [Nat.zero_le, ge_iff_le, if_true] at h
  rw [List.getElem?_append] at h
  split at h
  · rw [List.getElem?_take] at h
    split at h
    · exact Or.inr h
    · cases h
  · rw [List.getElem?_replicate] at h
    split at h
    · cases h; exact Or.inl rfl
    · cases h

theorem vresize_sub {α : Type} (c : core.clone.Clone α) (v r : alloc.vec.Vec α) (n : Std.Usize)
    (x : α) (hc : c.clone x = ok x) (h : alloc.vec.Vec.resize c v n x = ok r) :
    ∀ (q : Nat) y, r.val[q]? = some y → y = x ∨ v.val[q]? = some y := by
  unfold alloc.vec.Vec.resize at h
  split at h
  · cases h; exact fun q y e => resize_sub _ _ _ _ _ e
  · rw [hc] at h; simp only [bind_tc_ok] at h; cases h
    exact fun q y e => resize_sub _ _ _ _ _ e

/-- `Ipc::reach` keeps every space slot or adds `NO_TABLE` ones. -/
theorem reach_space (ipc r : Ipc) (p : Std.U32)
    (e : capabilities.core.ipc.types.Ipc.reach ipc p = ok r) :
    ∀ (q : Nat) y, r.space.val[q]? = some y →
      y = capabilities.core.ipc.types.NO_TABLE ∨ ipc.space.val[q]? = some y := by
  unfold capabilities.core.ipc.types.Ipc.reach at e
  simp only [lift, bind_tc_ok] at e
  obtain ⟨n, -, e⟩ := bind_ok_inv e
  split at e
  · obtain ⟨v, ev, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    cases e
    exact vresize_sub _ _ _ _ _ rfl ev
  · cases e; exact fun q y h => Or.inr h

/-- `Ipc::reset` changes no space slot but through `reach`. -/
theorem reset_space (ipc r : Ipc) (p : Std.U32)
    (e : capabilities.core.ipc.types.Ipc.reset ipc p = ok r) :
    ∀ (q : Nat) y, r.space.val[q]? = some y →
      y = capabilities.core.ipc.types.NO_TABLE ∨ ipc.space.val[q]? = some y := by
  unfold capabilities.core.ipc.types.Ipc.reset at e
  simp only [lift, bind_tc_ok] at e
  obtain ⟨s1, e1, e⟩ := bind_ok_inv e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  obtain ⟨_, -, e⟩ := bind_ok_inv e
  cases e
  exact reach_space ipc s1 p e1

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.reach_space
#print axioms NonosExtraction.SpaceMember.reset_space
