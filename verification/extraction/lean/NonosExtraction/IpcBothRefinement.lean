/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**The same reply, signal or wait by a member in both runs, of the Rust
(F-7).** The labels `.reply c m`, `.signal c h bits` and `.wait c h` name
only what the caller passes, so the same call by a thread acting in `D`,
answering `Ok` in each of two kernel states, extends both of two paired
runs: `reply_paired_both`, `signal_paired_both`, `wait_paired_both`. A
send or a receive is labelled with the thread the kernel took from a
queue, which may differ between the runs, and is not stated here.
-/

import NonosExtraction.NotifyPairRefinement
import NonosExtraction.IpcPairRefinement

open Aeneas Aeneas.Std Result ControlFlow Formal.Cap
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

section
variable {P : Plat} {kd : Std.U8 → Kind} {D : Pid → Prop} {b1 b2 s0 t0 : St} {t1 t2 : Tables}
  {ipc1 ipc2 : Ipc} {clock1 clock2 : Std.U64} {c h : Std.U32}

theorem reply_paired_both {ipc1' ipc2' : Ipc} {k1 k2 : Std.U64} {msg : Msg} {q1 q2 : _}
    (S1 : IpcShape ipc1) (S2 : IpcShape ipc2)
    (e1 : capabilities.core.ipc.reply.reply ipc1 clock1 c msg = ok (.Ok q1, ipc1', k1))
    (e2 : capabilities.core.ipc.reply.reply ipc2 clock2 c msg = ok (.Ok q2, ipc2', k2))
    (r : Paired P D s0 t0 (absI kd b1 t1 ipc1 clock1) (absI kd b2 t2 ipc2 clock2))
    (hD : D ((absI kd b1 t1 ipc1 clock1).ipc.space c.val)) :
    Paired P D s0 t0 (absI kd b1 t1 ipc1' k1) (absI kd b2 t2 ipc2' k2) :=
  Paired.both_as r ((spec_of (reply_refines P kd b1 t1 ipc1 clock1 c msg S1) e1).1 q1 rfl)
    ((spec_of (reply_refines P kd b2 t2 ipc2 clock2 c msg S2) e2).1 q2 rfl) hD

theorem signal_paired_both {n1 n2 n1' n2' : Notes} {k1 k2 : Std.U64} {bits : Std.U64}
    (hsig : P.signalRight = 0) (hkd : KindsNamed kd) (S1 : IpcShape ipc1) (S2 : IpcShape ipc2)
    (R1 : NotesRel t1 n1 b1.ipc.notif) (R2 : NotesRel t2 n2 b2.ipc.notif)
    (G1 : OneGen t1) (G2 : OneGen t2)
    (e1 : capabilities.core.ipc.notify.signal t1 ipc1 n1 clock1 c h bits = ok (.Ok (), n1', k1))
    (e2 : capabilities.core.ipc.notify.signal t2 ipc2 n2 clock2 c h bits = ok (.Ok (), n2', k2))
    (r : Paired P D s0 t0 (absI kd b1 t1 ipc1 clock1) (absI kd b2 t2 ipc2 clock2))
    (hD : D ((absI kd b1 t1 ipc1 clock1).ipc.space c.val)) :
    ∃ x1 x2 : Cap, cell t1 ⟨spaceV ipc1 c, h⟩ = some x1 ∧ cell t2 ⟨spaceV ipc2 c, h⟩ = some x2 ∧
      Paired P D s0 t0 (absI kd (sigBase b1 x1.object.val (bits.val ||| x1.badge.val)) t1 ipc1 k1)
        (absI kd (sigBase b2 x2.object.val (bits.val ||| x2.badge.val)) t2 ipc2 k2) := by
  obtain ⟨x1, h1, d1, -⟩ :=
    (spec_of (signal_refines P kd b1 t1 ipc1 n1 clock1 c h bits hsig hkd S1 R1 G1) e1).1 rfl
  obtain ⟨x2, h2, d2, -⟩ :=
    (spec_of (signal_refines P kd b2 t2 ipc2 n2 clock2 c h bits hsig hkd S2 R2 G2) e2).1 rfl
  exact ⟨x1, x2, h1, h2, Paired.both_as r d1 d2 hD⟩

theorem wait_paired_both {n1 n2 n1' n2' : Notes} {k1 k2 : Std.U64} {w1 w2 : _}
    (hwait : P.waitRight = 1) (hkd : KindsNamed kd) (S1 : IpcShape ipc1) (S2 : IpcShape ipc2)
    (R1 : NotesRel t1 n1 b1.ipc.notif) (R2 : NotesRel t2 n2 b2.ipc.notif)
    (G1 : OneGen t1) (G2 : OneGen t2)
    (e1 : capabilities.core.ipc.notify.wait t1 ipc1 n1 clock1 c h = ok (.Ok w1, n1', k1))
    (e2 : capabilities.core.ipc.notify.wait t2 ipc2 n2 clock2 c h = ok (.Ok w2, n2', k2))
    (r : Paired P D s0 t0 (absI kd b1 t1 ipc1 clock1) (absI kd b2 t2 ipc2 clock2))
    (hD : D ((absI kd b1 t1 ipc1 clock1).ipc.space c.val)) :
    ∃ x1 x2 : Cap, cell t1 ⟨spaceV ipc1 c, h⟩ = some x1 ∧ cell t2 ⟨spaceV ipc2 c, h⟩ = some x2 ∧
      Paired P D s0 t0 (absI kd (waitBase b1 c.val x1.object.val) t1 ipc1 k1)
        (absI kd (waitBase b2 c.val x2.object.val) t2 ipc2 k2) := by
  obtain ⟨x1, h1, -, d1, -⟩ :=
    (spec_of (wait_refines P kd b1 t1 ipc1 n1 clock1 c h hwait hkd S1 R1 G1) e1).1 w1 rfl
  obtain ⟨x2, h2, -, d2, -⟩ :=
    (spec_of (wait_refines P kd b2 t2 ipc2 n2 clock2 c h hwait hkd S2 R2 G2) e2).1 w2 rfl
  exact ⟨x1, x2, h1, h2, Paired.both_as r d1 d2 hD⟩
end

#print axioms reply_paired_both
#print axioms signal_paired_both
#print axioms wait_paired_both

end NonosExtraction.CapCoreView
