/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Table locality through `life::run` (F-7, frame half).** With `run_step`,
the specification theorems of `Formal.Cap.TableLocality` hold of the
extracted `life::run`:
* `run_table_locality`: a successful call changes a slot of process `q`
  only when a process acting in it is `q` or holds a capability to an
  object `q` also holds.
* `run_isolated_tables`: a set of processes that no acting outsider shares
  an object with keeps every one of its tables across a call made outside it.
* `run_isolated_objects` and `run_isolated_maps`: such a call changes no
  existing object private to the set, and no mapping of an address space
  private to it whose mappings name only memory objects private to it.
-/

import NonosExtraction.CapCoreLifeBadgeRefinement
import Formal.Cap.TableLocality
import Formal.Cap.Isolation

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
/-- **`life::run` changes a table only of its actor or of a process sharing
    an object with it.** -/
theorem run_table_locality (I : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock)) {q : Formal.Cap.Pid}
    (hc : Formal.Cap.TableChanged (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) q) :
    ∃ c, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c ∧
      (c = q ∨ Formal.Cap.Shares (absI kd base (tabs h) h.ipc h.clock) c q) :=
  Formal.Cap.table_locality I J
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) hc

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **`life::run` leaves the tables of an isolated set of processes.** -/
theorem run_isolated_tables (I : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock))
    (D : Formal.Cap.Pid → Prop)
    (hout : ∀ c, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c → ¬ D c)
    (hiso : ∀ c q, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c → D q →
      ¬ Formal.Cap.Shares (absI kd base (tabs h) h.ipc h.clock) c q)
    {q : Formal.Cap.Pid} (hq : D q) (hd : Formal.Cap.Handle) :
    (absI kd base (tabs h') h'.ipc h'.clock).lookup ⟨q, hd⟩ =
      (absI kd base (tabs h) h.ipc h.clock).lookup ⟨q, hd⟩ :=
  Formal.Cap.isolated_tables I J
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) D hout hiso hq hd

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **`life::run` keeps the existing objects private to an isolated set.** -/
theorem run_isolated_objects (D : Formal.Cap.Pid → Prop)
    (hout : ∀ c, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c → ¬ D c)
    {o : Formal.Cap.ObjRef} (hold : (absI kd base (tabs h) h.ipc h.clock).created o ≠ none)
    (hp : Formal.Cap.PrivateTo (absI kd base (tabs h) h.ipc h.clock) D o) :
    ¬ Formal.Cap.ObjChanged (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) o :=
  Formal.Cap.isolated_objects
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) D hout hold hp

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **`life::run` keeps the mappings private to an isolated set.** -/
theorem run_isolated_maps (D : Formal.Cap.Pid → Prop)
    (hout : ∀ c, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c → ¬ D c)
    {o : Formal.Cap.ObjRef} (hp : Formal.Cap.PrivateTo (absI kd base (tabs h) h.ipc h.clock) D o)
    (hm : ∀ va x, (absI kd base (tabs h) h.ipc h.clock).mem.maps o va = some x →
      Formal.Cap.PrivateTo (absI kd base (tabs h) h.ipc h.clock) D x.mo) :
    (absI kd base (tabs h') h'.ipc h'.clock).mem.maps o =
      (absI kd base (tabs h) h.ipc h.clock).mem.maps o :=
  Formal.Cap.isolated_maps
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) D hout hp hm
end

#print axioms run_table_locality
#print axioms run_isolated_tables
#print axioms run_isolated_objects
#print axioms run_isolated_maps

end NonosExtraction.CapCoreView
