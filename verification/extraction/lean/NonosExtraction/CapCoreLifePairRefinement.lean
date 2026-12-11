/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The same `life::run` call by a member, in two runs (F-7, proof target
F6).** `run_refines` names the whole label of a successful table call
(`actOf`: the caller, the handles, the rights and the badge of the call).
* `Ran`: the premises of `run_refines` for one successful call.
* `run_does`: the call is a specification step with the label `actOf`.
* `run_paired_both`: the same call by the same member of `D`, successful in
  two kernel states, extends two paired runs (`Formal.Cap.Paired.both`).
  With `run_paired_left` and `run_paired_right` every successful
  `life::run` call joins the runs `Formal.Cap.noninterference` speaks of.
-/

import NonosExtraction.CapCoreLifeViewRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- A successful `life::run` from a good kernel state. -/
structure Ran (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call) (h' : capabilities.core.life.Held) : Prop where
  good : Good P kd (tabs h)
  acts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val
  shape : IpcShape h.ipc
  len : h.ipc.th.val.length ≤ 2 ^ 32
  past : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running
  blk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
    (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val
  ran : capabilities.core.life.run h pid key call = ok (.Ok (), h')

section
variable (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (h64 : System.Platform.numBits = 64) (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (pid : Std.U32) (call : capabilities.core.types.Call)

include h64 hslots hkd in
/-- **A successful `life::run` is the specification call `actOf pid call`.** -/
theorem run_does {base : Formal.Cap.St} {h h' : capabilities.core.life.Held} {key : Std.Usize}
    (R : Ran P kd base h pid key call h') :
    Formal.Cap.StepAs P (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) (actOf pid call) :=
  (run_refines P kd base h pid key call _ h' R.good h64 hslots hkd R.acts R.shape R.len R.past
    R.blk R.ran).1 rfl

include h64 hslots hkd in
/-- **The same call by a member of `D` extends two paired runs.** -/
theorem run_paired_both (D : Formal.Cap.Pid → Prop) (s0 t0 b1 b2 : Formal.Cap.St)
    {h1 h1' h2 h2' : capabilities.core.life.Held} {k1 k2 : Std.Usize}
    (r : Formal.Cap.Paired P D s0 t0 (absI kd b1 (tabs h1) h1.ipc h1.clock)
      (absI kd b2 (tabs h2) h2.ipc h2.clock))
    (R1 : Ran P kd b1 h1 pid k1 call h1') (R2 : Ran P kd b2 h2 pid k2 call h2')
    (hD : D pid.val) :
    Formal.Cap.Paired P D s0 t0 (absI kd b1 (tabs h1') h1'.ipc h1'.clock)
      (absI kd b2 (tabs h2') h2'.ipc h2'.clock) := by
  refine Formal.Cap.Paired.both_as r (run_does P kd h64 hslots hkd pid call R1)
    (run_does P kd h64 hslots hkd pid call R2) ?_
  cases call <;> exact hD
end

#print axioms run_does
#print axioms run_paired_both

end NonosExtraction.CapCoreView
