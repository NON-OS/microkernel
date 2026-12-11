/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**A `life::run` outside `D` keeps what `D` sees (F-7).** With `run_by`,
`Formal.Cap.view_out` holds of the extracted `life::run`:
* `run_view_out`: with `D` separated, a successful call by a process outside
  `D` that takes no free pid of `D` leaves the state the same to `D`
  (`Formal.Cap.View`), whatever state `s0` it was the same as before.
* `run_paired_left`, `run_paired_right`: such a call is a step outside `D`
  of the runs `Formal.Cap.noninterference` is stated over (`Paired`), in
  either run. A call by a member is not: the refinement names its caller
  but not its label (`Formal.Cap.Does`).
-/

import NonosExtraction.CapCoreLifeActorRefinement
import Formal.Cap.Noninterference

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
    (I : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock))
    (K : Formal.Cap.SpaceInv (absI kd base (tabs h) h.ipc h.clock))

include G h64 hslots hkd hacts S hL hpast hblk e I J K in
/-- **A `life::run` outside a separated `D` keeps what `D` sees.** -/
theorem run_view_out (D : Formal.Cap.Pid → Prop) (s0 : Formal.Cap.St)
    (V : Formal.Cap.View D s0 (absI kd base (tabs h) h.ipc h.clock)) (hout : ¬ D pid.val)
    (hsep : Formal.Cap.Sep (absI kd base (tabs h) h.ipc h.clock) D)
    (M : Formal.Cap.MapSep (absI kd base (tabs h) h.ipc h.clock) D)
    (O : Formal.Cap.Owned (absI kd base (tabs h) h.ipc h.clock) D)
    (N : ∀ q, D q → Formal.Cap.Fresh (absI kd base (tabs h) h.ipc h.clock) q →
      Formal.Cap.Fresh (absI kd base (tabs h') h'.ipc h'.clock) q) :
    Formal.Cap.View D s0 (absI kd base (tabs h') h'.ipc h'.clock) := by
  obtain ⟨st, hb⟩ := run_by P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e
  exact Formal.Cap.view_out V I J K hb hout hsep M O N

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **A `life::run` outside `D` extends the first of two paired runs.** -/
theorem run_paired_left (D : Formal.Cap.Pid → Prop) (s0 t0 t1 : Formal.Cap.St)
    (r : Formal.Cap.Paired P D s0 t0 (absI kd base (tabs h) h.ipc h.clock) t1)
    (hout : ¬ D pid.val)
    (N : ∀ q, D q → Formal.Cap.Fresh (absI kd base (tabs h) h.ipc h.clock) q →
      Formal.Cap.Fresh (absI kd base (tabs h') h'.ipc h'.clock) q) :
    Formal.Cap.Paired P D s0 t0 (absI kd base (tabs h') h'.ipc h'.clock) t1 := by
  obtain ⟨st, hb⟩ := run_by P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e
  exact Formal.Cap.Paired.left r hb hout N

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **A `life::run` outside `D` extends the second of two paired runs.** -/
theorem run_paired_right (D : Formal.Cap.Pid → Prop) (s0 t0 s1 : Formal.Cap.St)
    (r : Formal.Cap.Paired P D s0 t0 s1 (absI kd base (tabs h) h.ipc h.clock))
    (hout : ¬ D pid.val)
    (N : ∀ q, D q → Formal.Cap.Fresh (absI kd base (tabs h) h.ipc h.clock) q →
      Formal.Cap.Fresh (absI kd base (tabs h') h'.ipc h'.clock) q) :
    Formal.Cap.Paired P D s0 t0 s1 (absI kd base (tabs h') h'.ipc h'.clock) := by
  obtain ⟨st, hb⟩ := run_by P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e
  exact Formal.Cap.Paired.right r hb hout N
end

#print axioms run_view_out
#print axioms run_paired_left
#print axioms run_paired_right

end NonosExtraction.CapCoreView
