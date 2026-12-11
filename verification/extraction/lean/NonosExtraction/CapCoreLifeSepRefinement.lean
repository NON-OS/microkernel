/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A separated set of processes through `life::run` (F-7).** With `run_step`,
`Formal.Cap.sep_step` holds of the extracted `life::run`:
* `run_sep`: a successful call, by a member or by an outsider, keeps a set
  of processes separated: after it no outsider holds a capability to an
  object a member holds, and no reply is owed across the boundary of the set.

Separation is the premise of `Formal.Cap.local_respect` and
`Formal.Cap.outside_run_kept`, which are stated over a specification step
with its actor named (`Formal.Cap.StepBy`); this module does not name the actor
of a `life::run` call.
-/

import NonosExtraction.CapCoreLifeBadgeRefinement
import Formal.Cap.OutRun

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

section
variable (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call) (h' : capabilities.core.life.Held)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val)
    (e : capabilities.core.life.run h pid key call = ok (.Ok (), h'))

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **`life::run` keeps a separated set of processes separated.** -/
theorem run_sep (I : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock))
    (D : Formal.Cap.Pid → Prop)
    (hsep : Formal.Cap.Sep (absI kd base (tabs h) h.ipc h.clock) D) :
    Formal.Cap.Sep (absI kd base (tabs h') h'.ipc h'.clock) D :=
  Formal.Cap.sep_step I J
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) hsep
end

#print axioms run_sep

end NonosExtraction.CapCoreView
