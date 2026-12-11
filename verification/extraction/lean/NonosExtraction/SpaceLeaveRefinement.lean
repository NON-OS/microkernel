/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A leave keeps every space listed.** `leave_member`: after
`member::leave` (src/capabilities/core/member.rs), as Aeneas extracted it,
`SpaceListed` still holds. The leaving thread gets `NO_TABLE`, every other
thread of the group stays in its list (`leave_shape`), and the close that
follows an emptied list keeps it (`close_member`). With `join_member`, the
two writers of member lists that threads go through keep the invariant.
-/
import NonosExtraction.LeaveShapeRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem leave_member (h h' : Held) (group : Std.U32) (key : Std.Usize) (tid : Std.U32)
    (S : IpcShape h.ipc) (ht : tid.val < h.ipc.th.val.length)
    (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hempty : ∀ v : alloc.vec.Vec Std.U32, alloc.vec.Vec.is_empty Global v = ok true → v.val = [])
    (hm : SpaceListed h) (b : Bool)
    (hstep : capabilities.core.member.leave h group key tid = ok (b, h')) : SpaceListed h' := by
  rcases leave_shape h h' group key tid S ht hempty b hstep with
    ⟨-, rfl⟩ | ⟨hg, v2, h1, w, i2, hkeep, hmem, -, hsp, hth, hcase⟩
  · exact hm
  have hgv : (UScalar.cast .Usize group).val = group.val := cast_u32_usize group
  have htv : (UScalar.cast .Usize tid).val = tid.val := cast_u32_usize tid
  have hts : tid.val < i2.space.val.length := by
    rw [hsp]; have : h.ipc.th.val.length = h.ipc.space.val.length := S.space; omega
  have hH : SpaceListed (lvHeld h1 w i2
      (i2.space.set (UScalar.cast .Usize tid) capabilities.core.ipc.types.NO_TABLE)) := by
    intro t x hx hn
    simp only [lvHeld, alloc.vec.Vec.set, htv] at hx
    rw [getElem?_set_nat _ _ _ _ hts] at hx
    by_cases htt : t = tid.val
    · rw [if_pos htt] at hx; cases hx; exact absurd rfl hn
    rw [if_neg htt, hsp] at hx
    obtain ⟨m, hmx, y, hy, hyt⟩ := hm t x hx hn
    unfold Listed lvHeld
    simp only [hmem, alloc.vec.Vec.set, hgv]
    rw [getElem?_set_nat _ _ _ _ hg]
    by_cases hxg : x.val = group.val
    · rw [if_pos hxg]
      refine ⟨v2, rfl, y, hkeep y ?_ ?_, hyt⟩
      · rw [hxg, List.getElem?_eq_getElem hg] at hmx
        injection hmx with hmx; rw [hmx]; exact hy
      · intro e; apply htt; rw [← hyt, e]
    · rw [if_neg hxg]; exact ⟨m, hmx, y, hy, hyt⟩
  rcases hcase with ⟨-, rfl⟩ | ⟨-, hv2, hc⟩
  · exact hH
  refine close_member _ h' group key (by simp only [lvHeld]; omega) hH ?_ hc
  rintro t ⟨m, hmx, y, hy, -⟩
  simp only [lvHeld, hmem, alloc.vec.Vec.set, hgv] at hmx
  rw [List.getElem?_set_self hg] at hmx
  injection hmx with hmx; subst hmx
  rw [hv2] at hy; cases hy

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.leave_member
