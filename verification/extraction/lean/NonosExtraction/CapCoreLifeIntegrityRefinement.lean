/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Integrity and authority confinement of `life::run` (M3 on the extracted
core).** `run_refines` makes every successful table call through the
extracted `life::run` one `Formal.Cap.Step` of `absI`, so the
specification integrity and confinement theorems hold of it:
* `run_slot_integrity`: a call that changes a capability slot of an
  existing object was made possible by a process, acting, that holds a
  capability to that object.
* `run_confined`: a call keeps every holding inside a transfer-closed
  policy that covered the holdings before it.
-/

import NonosExtraction.CapCoreLifeRunRefinement
import Formal.Cap.Integrity
import Formal.Cap.Confine

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

/-- **`life::run` changes a slot only on authority over its object.** -/
theorem run_slot_integrity (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call) (h' : capabilities.core.life.Held)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val)
    (hinv : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (e : capabilities.core.life.run h pid key call = ok (.Ok (), h'))
    {o : Formal.Cap.ObjRef} (hold : (absI kd base (tabs h) h.ipc h.clock).created o ≠ none)
    (hc : Formal.Cap.SlotChanged (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) o) :
    ∃ c, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c ∧
      Formal.Cap.Holds (absI kd base (tabs h) h.ipc h.clock) c o :=
  Formal.Cap.slot_integrity hinv
    ((run_refines P kd base h pid key call _ h' G h64 hslots hkd hacts S hL hpast hblk e).1 rfl).step
    hold hc

/-- **`life::run` keeps holdings inside a transfer-closed policy.** -/
theorem run_confined (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind)
    (base : Formal.Cap.St) (h : capabilities.core.life.Held) (pid : Std.U32) (key : Std.Usize)
    (call : capabilities.core.types.Call) (h' : capabilities.core.life.Held)
    (G : Good P kd (tabs h)) (h64 : System.Platform.numBits = 64)
    (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (hacts : Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) pid.val)
    (S : IpcShape h.ipc) (hL : h.ipc.th.val.length ≤ 2 ^ 32)
    (hpast : ∀ q, h.ipc.th.length ≤ q → base.ipc.th q = .running)
    (hblk : ∀ q x y, h.ipc.th.val[q]? = some x → h.ipc.space.val[q]? = some y →
      (tAbs x).slot ≠ none → spaceAbs (tabs h).length q y = y.val)
    (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock))
    (pas : Formal.Cap.Pid → Formal.Cap.ObjRef → Prop) (hcl : Formal.Cap.TransferClosed pas)
    (hin : ∀ p o, Formal.Cap.Holds (absI kd base (tabs h) h.ipc h.clock) p o → pas p o)
    (e : capabilities.core.life.run h pid key call = ok (.Ok (), h'))
    {p : Formal.Cap.Pid} {o : Formal.Cap.ObjRef}
    (hold : (absI kd base (tabs h) h.ipc h.clock).created o ≠ none)
    (hh : Formal.Cap.Holds (absI kd base (tabs h') h'.ipc h'.clock) p o) : pas p o :=
  Formal.Cap.authority_confinement pas hcl hin J
    ((run_refines P kd base h pid key call _ h' G h64 hslots hkd hacts S hL hpast hblk e).1 rfl).step
    hold hh

#print axioms run_slot_integrity
#print axioms run_confined

end NonosExtraction.CapCoreView
