/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A join keeps every space listed.** `join_member`: after
`member::join` (src/capabilities/core/member.rs), as Aeneas extracted it,
`SpaceListed` still holds: the joining thread names the group whose list it
was appended to, every other slot is as before or `NO_TABLE`, and member
lists only grow.
-/
import NonosExtraction.JoinShapeRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem join_member (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (hm : SpaceListed h)
    (hstep : capabilities.core.member.join h group key tid = ok h') : SpaceListed h' := by
  rcases join_shape h h' group key tid S hstep with rfl | ⟨hm'', v2, i2, w1, hv2, hts', hsp, -, rfl⟩
  · exact hm
  have hgv : (UScalar.cast .Usize group).val = group.val := cast_u32_usize group
  have htv : (UScalar.cast .Usize tid).val = tid.val := cast_u32_usize tid
  /- Member lists only grow: group `group` gains `tid`, the others stay. -/
  have grow : ∀ g t, Listed h g t → Listed
      (joinHeld h (h.members.set (UScalar.cast .Usize group) v2) w1 i2
        (i2.space.set (UScalar.cast .Usize tid) group)) g t := by
    rintro g t ⟨m, hmg, y, hy, hyt⟩
    unfold Listed joinHeld
    simp only [alloc.vec.Vec.set, hgv]
    rw [getElem?_set_nat _ _ _ _ hm'']
    by_cases hg : g = group.val
    · subst hg
      rw [List.getElem?_eq_getElem hm''] at hmg
      simp only [if_true]
      refine ⟨v2, rfl, y, ?_, hyt⟩
      rw [hv2]
      cases hmg; exact List.mem_append_left _ hy
    · simp only [if_neg hg]; exact ⟨m, hmg, y, hy, hyt⟩
  intro t x hx hn
  simp only [joinHeld, alloc.vec.Vec.set, htv] at hx
  rw [getElem?_set_nat _ _ _ _ hts'] at hx
  by_cases ht : t = tid.val
  · rw [if_pos ht] at hx
    cases hx
    unfold Listed joinHeld
    simp only [alloc.vec.Vec.set, hgv]
    rw [getElem?_set_nat _ _ _ _ hm'', if_pos rfl]
    exact ⟨v2, rfl, tid, by rw [hv2]; simp, ht.symm⟩
  · rw [if_neg ht, hsp t] at hx
    unfold grown at hx
    split at hx
    · exact grow _ _ (hm t x hx hn)
    · split at hx
      · cases hx; exact absurd rfl hn
      · cases hx

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.join_member
