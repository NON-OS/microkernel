/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The caller of `life::run` is the actor of its step (F-7, proof target
F2).** `run_refines` names the process a successful table call is taken by:
the `pid` argument of the call (`Formal.Cap.StepOf`). The theorems of the
specification that name the actor then hold of the extracted `life::run`:
* `run_by`: the step is taken by `pid`.
* `run_table_by`: a table the call changed is the table of `pid`, or of a
  process that holds an object `pid` holds.
* `run_thread_by`: a thread whose state the call changed acts for `pid`, for
  a process sharing an object with `pid`, or waits for a reply of a thread
  of `pid`.
* `run_local_respect`: a call by a process apart from a set `D` keeps
  everything of `D`.
* `run_outside_kept`: with `D` separated, a call by any process outside `D`
  keeps everything of `D`; `run_sep` keeps `D` separated for the next call.
-/

import NonosExtraction.CapCoreLifeSepRefinement
import Formal.Cap.StepOf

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

include G h64 hslots hkd hacts S hL hpast hblk e in
/-- **A successful `life::run` is a specification step taken by `pid`.** -/
theorem run_by : Formal.Cap.StepOf P (absI kd base (tabs h) h.ipc h.clock)
    (absI kd base (tabs h') h'.ipc h'.clock) pid.val := by
  have := ((run_refines P kd base h pid key call _ h' G h64 hslots hkd hacts S hL hpast hblk e).1 rfl).of
  cases call <;> exact this

include G h64 hslots hkd hacts S hL hpast hblk e I J in
/-- **A table `life::run` changed is one `pid` reaches.** -/
theorem run_table_by {q : Formal.Cap.Pid}
    (hc : Formal.Cap.TableChanged (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) q) :
    pid.val = q ∨ Formal.Cap.Shares (absI kd base (tabs h) h.ipc h.clock) pid.val q := by
  obtain ⟨st, hb⟩ := run_by P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e
  exact (Formal.Cap.table_by I J hb hc).2

include G h64 hslots hkd hacts S hL hpast hblk e I J K in
/-- **A thread state `life::run` changed has its cause at `pid`.** -/
theorem run_thread_by {t : Formal.Cap.Pid}
    (hc : (absI kd base (tabs h) h.ipc h.clock).ipc.th t ≠
      (absI kd base (tabs h') h'.ipc h'.clock).ipc.th t) :
    pid.val = (absI kd base (tabs h) h.ipc h.clock).ipc.space t ∨
      Formal.Cap.Shares (absI kd base (tabs h) h.ipc h.clock) pid.val
        ((absI kd base (tabs h) h.ipc h.clock).ipc.space t) ∨
      ∃ u, (absI kd base (tabs h) h.ipc h.clock).ipc.th t = Formal.Cap.TState.replyWait u ∧
        pid.val = (absI kd base (tabs h) h.ipc h.clock).ipc.space u := by
  obtain ⟨st, hb⟩ := run_by P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e
  exact Formal.Cap.thread_by I J K hb hc

include G h64 hslots hkd hacts S hL hpast hblk e I J K in
/-- **Local respect: `life::run` by a process apart from `D` keeps `D`.** -/
theorem run_local_respect (D : Formal.Cap.Pid → Prop)
    (A : Formal.Cap.Apart (absI kd base (tabs h) h.ipc h.clock) D pid.val) :
    Formal.Cap.Kept D (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) := by
  obtain ⟨st, hb⟩ := run_by P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e
  exact Formal.Cap.local_respect I J K hb A

include G h64 hslots hkd hacts S hL hpast hblk e I J K in
/-- **With `D` separated, `life::run` by a process outside `D` keeps `D`.** -/
theorem run_outside_kept (D : Formal.Cap.Pid → Prop)
    (hsep : Formal.Cap.Sep (absI kd base (tabs h) h.ipc h.clock) D) (hout : ¬ D pid.val) :
    Formal.Cap.Kept D (absI kd base (tabs h) h.ipc h.clock)
      (absI kd base (tabs h') h'.ipc h'.clock) :=
  run_local_respect P kd base h pid key call h' G h64 hslots hkd hacts S hL hpast hblk e I J K D
    (Formal.Cap.apart_of_sep hsep hout)
end

#print axioms run_by
#print axioms run_table_by
#print axioms run_thread_by
#print axioms run_local_respect
#print axioms run_outside_kept

end NonosExtraction.CapCoreView
