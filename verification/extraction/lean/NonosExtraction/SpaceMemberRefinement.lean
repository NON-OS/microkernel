/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**A thread space names a group that lists the thread.** `SpaceListed`: every
space slot of the IPC state other than `NO_TABLE` names a group whose member
list holds the thread. Under it a thread in no member list has an idle slot
(`spaceIdle_of_member`), the space half of `JoinFresh.SpaceIdle`.
`join_member` (`SpaceJoinRefinement.lean`) proves that `member::join`
keeps it.
-/
import NonosExtraction.JoinFreshRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView NonosExtraction.JoinFresh

/-- The member list of group `g` holds thread `t`. -/
def Listed (h : Held) (g : Nat) (t : Nat) : Prop :=
  ∃ m, h.members.val[g]? = some m ∧ ∃ y ∈ m.val, y.val = t

def SpaceListed (h : Held) : Prop :=
  ∀ t (x : Std.U32), h.ipc.space.val[t]? = some x →
    x ≠ capabilities.core.ipc.types.NO_TABLE → Listed h x.val t

theorem spaceIdle_of_member (h : Held) (tid : Std.U32) (hm : SpaceListed h)
    (hno : ∀ g, ¬ Listed h g tid.val) : SpaceIdle h.ipc tid := by
  intro x hx
  by_cases hn : x = capabilities.core.ipc.types.NO_TABLE
  · exact Or.inl hn
  · exact absurd (hm _ x hx hn) (hno x.val)

/-- `Vec.push` appends. -/
theorem push_val {α : Type} (v r : alloc.vec.Vec α) (x : α)
    (h : alloc.vec.Vec.push v x = ok r) : r.val = v.val ++ [x] := by
  unfold alloc.vec.Vec.push at h
  simp only at h
  split at h
  · cases h; simp
  · cases h

end NonosExtraction.SpaceMember

#print axioms NonosExtraction.SpaceMember.spaceIdle_of_member
