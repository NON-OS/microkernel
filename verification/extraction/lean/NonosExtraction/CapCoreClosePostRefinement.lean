/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What `close` writes after its Delete loop**, piece by piece, for
`close_refines` (`CapCoreCloseRefinesRefinement.lean`): `reach` of a pid
the IPC vectors already hold changes nothing; emptying table `p` removes
process `p` from the abstract state and nothing else; and `closeBase`
carries the two ghost fields `exit` changes that the kernel does not
store, the process objects and the made-object count.
-/

import NonosExtraction.CapCoreCancelAbsRefinement
import NonosExtraction.CapCoreLeaveInvRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The base after `exit` of `p`: the ghost process-object map forgets `p`
    and `p` made-object count is zero, as `exitPost` does. -/
def closeBase (base : Formal.Cap.St) (p : Nat) : Formal.Cap.St :=
  { base with
    procObj := fun o => if base.procObj o = some p then none else base.procObj o
    made := Formal.Cap.setF base.made p 0 }

/-- `reach` of a pid the vectors already hold changes nothing. -/
theorem reach_noop (ipc : Ipc) (p : Std.U32) (hp : p.val < ipc.th.val.length) :
    capabilities.core.ipc.types.Ipc.reach ipc p = ok ipc := by
  unfold capabilities.core.ipc.types.Ipc.reach
  simp only [lift, bind_tc_ok]
  have he := UScalar.add_equiv (UScalar.cast UScalarTy.Usize p) 1#usize
  cases hn : UScalar.cast UScalarTy.Usize p + 1#usize with
  | fail _ =>
    rw [hn] at he; exfalso; apply he
    simp only [UScalar.inBounds, cast_u32_usize]; scalar_tac
  | div => rw [hn] at he; exact he.elim
  | ok n =>
    rw [hn] at he; simp only [bind_tc_ok]
    have hnv : n.val = p.val + 1 := by rw [he.2.1, cast_u32_usize]; rfl
    rw [if_neg (by scalar_tac)]

theorem liveN_set_empty (t : Tables) (i : Std.Usize) (q : Nat) (hi : i.val < t.val.length) :
    liveN (t.set i capabilities.core.types.Table.EMPTY) q = if q = i.val then false else liveN t q := by
  unfold liveN
  rw [Slice.set_val_eq]
  by_cases hq : q = i.val
  · subst hq; rw [List.getElem?_set_self hi]; simp [capabilities.core.types.Table.EMPTY]
  · rw [List.getElem?_set_ne (Ne.symm hq), if_neg hq]

theorem cellN_set_ne (t : Tables) (i : Std.Usize) (q h : Nat) (hq : q ≠ i.val) :
    cellN (t.set i capabilities.core.types.Table.EMPTY) q h = cellN t q h := by
  unfold cellN
  split
  · split
    · unfold cell; rw [Slice.set_val_eq]; simp only [refOf_pid]
      rw [List.getElem?_set_ne (Ne.symm hq)]
    · rfl
  · rfl

theorem maskN_set_ne (t : Tables) (i : Std.Usize) (q : Nat) (hq : q ≠ i.val) :
    maskN (t.set i capabilities.core.types.Table.EMPTY) q = maskN t q := by
  unfold maskN; rw [Slice.set_val_eq, List.getElem?_set_ne (Ne.symm hq)]

/-- **Emptying table `p`** takes process `p` out of the abstract state. -/
theorem procs_set_empty (kd : Std.U8 → Formal.Cap.Kind) (b b' : Formal.Cap.St) (t : Tables)
    (c c' : Std.U64) (i : Std.Usize) (hi : i.val < t.val.length) :
    (abs kd b (t.set i capabilities.core.types.Table.EMPTY) c).procs =
      Formal.Cap.setF (abs kd b' t c').procs i.val none := by
  funext q
  unfold abs Formal.Cap.setF
  simp only
  rw [liveN_set_empty t i q hi]
  by_cases hq : q = i.val
  · simp [hq]
  · rw [if_neg hq, if_neg hq, maskN_set_ne t i q hq]
    simp only [cellN_set_ne t i q _ hq]

/-- `cancel_gone` leaves every thread waiting on a reply as it was, and
    makes no thread wait on one. -/
theorem cgTh_replyWait (t : Tables) (sp : List Std.U32) (q r : Nat) (x : TSt) :
    tAbs (cgTh t sp q x) = .replyWait r ↔ tAbs x = .replyWait r := by
  cases x with
  | SendBlocked ep h b m c =>
    simp only [cgTh]; split <;> simp [tAbs]
  | RecvBlocked ep h b =>
    simp only [cgTh]; split <;> simp [tAbs]
  | Running => rfl
  | ReplyWait s => rfl

#print axioms procs_set_empty
#print axioms cgTh_replyWait

end NonosExtraction.CapCoreView
