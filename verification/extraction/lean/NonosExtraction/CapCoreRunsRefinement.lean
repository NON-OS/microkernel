/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. See <https://www.gnu.org/licenses/>.

**The runs of the capability core (F-6).** `Runs P kd base h b' h'`: from
the kernel state `h` with the ghost base `base`, a sequence of core entries
reaches `h'` with the base `b'`. Each entry is taken by a caller that acts
(`Formal.Cap.Acts`) or names a thread the vectors hold: `life::run` with
any answer, `mask::set_mask` (the mask within the ceiling, the clock with
room), `member::join` of a thread no table holds with an idle space slot
(`joinBase`), `member::leave` that does not close, of a member or of a
leader whose table stays live (`leaveBase`), and `life::close` by a process
that acts, owns no other space and holds no message (`closeBase`), and the
leave of the last member of a group whose pid acts on it, which closes the
group (`closeBase` over `leaveBase`). A join, a leave that does not close
or a close that changes nothing leaves the run where it was. `runs_reachable`
(CapCoreLifeRunsRefinement.lean) is the theorem over it.
-/

import NonosExtraction.CapCoreMaskReadyRefinement
import NonosExtraction.LeaveReadyRefinement
import NonosExtraction.JoinFreshRefinement
import NonosExtraction.LeaveLastRunsRefinement

open Aeneas Aeneas.Std Result ControlFlow
open nonos_m_capabilities_core_step

namespace NonosExtraction.CapCoreView

/-- A sequence of core entries, each by a caller that acts, with the ghost base. -/
inductive Runs (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (base : Formal.Cap.St)
    (h : Held) : Formal.Cap.St → Held → Prop
  | refl : Runs P kd base h base h
  | call {b1 : Formal.Cap.St} {h1 h2 : Held} {pid : Std.U32} {key : Std.Usize}
      {call : capabilities.core.types.Call}
      {res : core.result.Result Unit capabilities.core.waits.Refused} :
      Runs P kd base h b1 h1 → Formal.Cap.Acts (absI kd b1 (tabs h1) h1.ipc h1.clock) pid.val →
      capabilities.core.life.run h1 pid key call = ok (res, h2) → Runs P kd base h b1 h2
  | mask {b1 : Formal.Cap.St} {h1 h2 : Held} {pid : Std.U32} {key gone : Std.Usize}
      {m : Std.U64} : Runs P kd base h b1 h1 →
      Formal.Cap.Acts (absI kd b1 (tabs h1) h1.ipc h1.clock) pid.val →
      h1.clock.val + 4096 ≤ U64.max → Formal.Within m.val P.ceiling →
      capabilities.core.mask.set_mask h1 pid key m = ok (gone, h2) → Runs P kd base h b1 h2
  | join {b1 : Formal.Cap.St} {h1 h2 : Held} {group tid : Std.U32} {key : Std.Usize} :
      Runs P kd base h b1 h1 →
      Formal.Cap.Acts (absI kd b1 (tabs h1) h1.ipc h1.clock) group.val →
      ¬ PidFresh.Holds h1.tables tid → JoinFresh.SpaceIdle h1.ipc tid →
      capabilities.core.member.join h1 group key tid = ok h2 → h2 ≠ h1 →
      Runs P kd base h (joinBase b1 tid.val) h2
  | leave {b1 : Formal.Cap.St} {h1 h2 : Held} {group tid : Std.U32} {key : Std.Usize} :
      Runs P kd base h b1 h1 → tid.val < h1.ipc.th.val.length →
      ((absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.space tid.val ≠ tid.val ∨
        (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.space tid.val = tid.val ∧
        (absI kd b1 (tabs h1) h1.ipc h1.clock).maskOf tid.val ≠ none) →
      capabilities.core.member.leave h1 group key tid = ok (false, h2) → h2 ≠ h1 →
      Runs P kd base h (leaveBase b1 tid.val) h2
  | close {b1 : Formal.Cap.St} {h1 h2 : Held} {pid : Std.U32} {key : Std.Usize} :
      Runs P kd base h b1 h1 → pid.val < h1.ipc.th.val.length →
      Formal.Cap.Acts (absI kd b1 (tabs h1) h1.ipc h1.clock) pid.val →
      h1.clock.val + 4096 ≤ U64.max →
      (∀ u, (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.space u = pid.val → u = pid.val) →
      (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.inbox pid.val = none →
      capabilities.core.life.close h1 pid key = ok h2 → h2 ≠ h1 →
      Runs P kd base h (closeBase b1 pid.val) h2
  | leaveLast {b1 : Formal.Cap.St} {h1 h2 : Held} {group tid : Std.U32} {key : Std.Usize} :
      Runs P kd base h b1 h1 → tid.val < h1.ipc.th.val.length →
      group.val < h1.ipc.th.val.length → h1.clock.val + 4096 ≤ U64.max →
      (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.space tid.val = group.val →
      (absI kd b1 (tabs h1) h1.ipc h1.clock).maskOf group.val ≠ none →
      (tid.val ≠ group.val →
        (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.th group.val = .running ∧
        (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.space group.val = group.val) →
      (∀ u, (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.space u = group.val →
        u = group.val ∨ u = tid.val) →
      (tid.val ≠ group.val → (absI kd b1 (tabs h1) h1.ipc h1.clock).ipc.inbox group.val = none) →
      capabilities.core.member.leave h1 group key tid = ok (true, h2) →
      Runs P kd base h (closeBase (leaveBase b1 tid.val) group.val) h2

end NonosExtraction.CapCoreView
