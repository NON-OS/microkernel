/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What `retain` keeps in a leave.** `retain_keeps`: the `retain` that
`member::leave` (src/capabilities/core/member.rs) runs over the member
list of the group, with the closure `|&t| t != tid` as Aeneas extracted
it, keeps every member other than `tid`.
-/
import NonosExtraction.ModCapabilitiesCoreStep.Funs
import NonosExtraction.CapCoreAbandonRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

theorem retain_keeps (tid : Std.U32) :
    ∀ (l r : List Std.U32), _root_.retainList
      capabilities.core.member.leave.closure.Insts.CoreOpsFunctionFnMutTupleSharedU32Bool l tid = ok r →
      ∀ y ∈ l, y ≠ tid → y ∈ r
  | [], _, _, y, hy, _ => by cases hy
  | x :: xs, r, e, y, hy, hne => by
    simp only [_root_.retainList,
      capabilities.core.member.leave.closure.Insts.CoreOpsFunctionFnMutTupleSharedU32Bool.call_mut,
      bind_tc_ok] at e
    obtain ⟨rest, er, e⟩ := bind_ok_inv e
    injection e with e
    subst e
    rcases List.mem_cons.mp hy with rfl | hy'
    · simp [hne]
    · have := retain_keeps tid xs rest er y hy' hne
      split <;> simp [this]

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.retain_keeps
