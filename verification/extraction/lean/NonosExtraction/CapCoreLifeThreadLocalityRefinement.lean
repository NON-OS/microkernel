/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**Thread locality through `life::run` (F-7, frame half).** With `run_step`,
the specification theorems of `Formal.Cap.ThreadLocality` hold of the
extracted `life::run`:
* `run_thread_locality`: a successful call changes what thread `t` is doing
  only for a cause of `Formal.Cap.ThreadCause`: a process acting in it is the
  process of `t` or holds a capability to an object that process also holds,
  or `t` waits on a reply from a thread whose process acts or which ends, or
  `t` itself ends.
* `run_isolated_threads`: a call made outside a set of processes, which no
  acting outsider shares an object with and none of whose threads ends in
  it, leaves what a thread of the set is doing, when that thread waits on a
  reply only from a thread of the set.
-/

import NonosExtraction.CapCoreLifeBadgeRefinement
import Formal.Cap.ThreadLocality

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
/-- **`life::run` changes what a thread is doing only for a cause of
    `Formal.Cap.ThreadCause`.** -/
theorem run_thread_locality (I : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock)) {t : Formal.Cap.Pid}
    (hc : (absI kd base (tabs h) h.ipc h.clock).ipc.th t ≠
      (absI kd base (tabs h') h'.ipc h'.clock).ipc.th t) :
    Formal.Cap.ThreadCause (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) t :=
  Formal.Cap.thread_locality I J
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e) hc

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **`life::run` leaves the threads of an isolated set of processes.** -/
theorem run_isolated_threads (I : Formal.Cap.Inv P (absI kd base (tabs h) h.ipc h.clock))
    (J : Formal.Cap.IpcInv P (absI kd base (tabs h) h.ipc h.clock))
    (D : Formal.Cap.Pid → Prop)
    (hout : ∀ c, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c → ¬ D c)
    (hiso : ∀ c q, Formal.Cap.Acts (absI kd base (tabs h) h.ipc h.clock) c → D q →
      ¬ Formal.Cap.Shares (absI kd base (tabs h) h.ipc h.clock) c q)
    (hend : ∀ u, Formal.Cap.Ends (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) u →
      ¬ D ((absI kd base (tabs h) h.ipc h.clock).ipc.space u))
    {t : Formal.Cap.Pid} (ht : D ((absI kd base (tabs h) h.ipc h.clock).ipc.space t))
    (hrep : ∀ u, (absI kd base (tabs h) h.ipc h.clock).ipc.th t = .replyWait u →
      D ((absI kd base (tabs h) h.ipc h.clock).ipc.space u)) :
    (absI kd base (tabs h') h'.ipc h'.clock).ipc.th t =
      (absI kd base (tabs h) h.ipc h.clock).ipc.th t :=
  Formal.Cap.isolated_threads I J
    (run_step P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e)
    D hout hiso hend ht hrep
end

#print axioms run_thread_locality
#print axioms run_isolated_threads

end NonosExtraction.CapCoreView
