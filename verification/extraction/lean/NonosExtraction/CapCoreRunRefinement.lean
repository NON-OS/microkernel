/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Each table step with its post-state named.** `step_exact` gives every
the specification step of call with the state after written out: `cancelled` of
the state before and the tables after for the three calls that can empty a
slot (Move, Delete, Revoke), the tables after for Copy and Mint. It is what
`life::run` composes with `cancel_gone` (`cancel_gone_abs`) to carry the
IPC state through a table step.
-/

import NonosExtraction.CapCoreStepRefinement
import NonosExtraction.CapCoreReachRefinement
import NonosExtraction.CapCoreCancelAbsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- The state of the specification after `call`, from `s` before and `x` the
    tables after: a call that can empty a slot also cancels the threads
    blocked through one. -/
def postOf : capabilities.core.types.Call → Formal.Cap.St → Formal.Cap.St → Formal.Cap.St
  | .Move _ _ => Formal.Cap.cancelled
  | .Delete _ => Formal.Cap.cancelled
  | .Revoke _ => Formal.Cap.cancelled
  | _ => fun _ x => x

/-- The label of a table call by `c`. -/
def actOf (c : Std.U32) : capabilities.core.types.Call → Formal.Cap.Act
  | .Copy hs hd rights => .copy c.val hs.val hd.val rights.val
  | .Mint hs hd rights b => .mint c.val hs.val hd.val rights.val b.val
  | .Move hs hd => .move c.val hs.val hd.val
  | .Delete h => .delete c.val h.val
  | .Revoke h => .revoke c.val h.val

/-- **Each call step, with the post-state and the label named.** -/
theorem step_exact (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (t : Tables) (clock : Std.U64) (c : Std.U32)
    (call : capabilities.core.types.Call)
    (hslots : P.slots = 4096) (hrow : ∀ T ∈ t.val, T.slots.length ≤ 4096)
    (hcls : ClassesNamed P kd t) (hkd : KindsNamed kd)
    (O : IdxOk t) (hpa : ParAddr t) (hlc : LinksCover t) (hsz : 2 * total t + 2 ≤ Usize.max)
    (hacts : Formal.Cap.Acts (abs kd base t clock) c.val) :
    capabilities.core.step.step t clock c call ⦃ r =>
      (r.1 = .Ok () → Formal.Cap.StepAs P (abs kd base t clock)
        (postOf call (abs kd base t clock) (abs kd base r.2.1 r.2.2)) (actOf c call)) ∧
      (r.1 ≠ .Ok () → r.2 = (t, clock)) ⦄ := by
  match call with
  | .Copy hs hd rights =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact copy_refines P kd base t clock c hs hd rights hslots hrow hcls hacts
    · simp
  | .Mint hs hd rights b =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact mint_refines P kd base t clock c hs hd rights b hslots hrow hcls hkd hacts
    · simp
  | .Move hs hd =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact move_refines P kd base t clock c hs hd hslots hrow hcls O hlc hsz hacts
    · simp
  | .Delete h =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact delete_refines P kd base t clock c h O hpa hsz hacts
    · simp
  | .Revoke h =>
    unfold capabilities.core.step.step; rw [live_spec]; simp only [bind_tc_ok]
    split
    · exact revoke_refines_all P kd base t clock c h O hsz hacts
    · simp

#print axioms step_exact

end NonosExtraction.CapCoreView
