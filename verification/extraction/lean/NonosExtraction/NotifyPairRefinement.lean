/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Notification calls in two paired runs, of the Rust (F-7).** A signal
or a wait of the extracted code that answers `Ok`, made by a thread acting
outside `D`, extends one of two paired runs, from the labels
`signal_refines` and `wait_refines` name: `signal_paired_left`,
`wait_paired_left` and the right forms. The state reached is read with
the base the refinement names (`sigBase`, `waitBase`), for the capability
`k` the call went through.
-/

import NonosExtraction.IpcFreshRefinement
import NonosExtraction.CapCoreNotifyRefinement
import NonosExtraction.CapCoreLifeRunRefinement

open Aeneas Aeneas.Std Result ControlFlow Formal.Cap
open nonos_m_capabilities_core_step

set_option linter.hashCommand false

namespace NonosExtraction.CapCoreView

section
variable {P : Plat} {kd : Std.U8 → Kind} {D : Pid → Prop} {base s0 t0 x1 : St} {t : Tables}
  {ipc : Ipc} {notes notes' : Notes} {clock clock' : Std.U64} {c h : Std.U32}

theorem signal_paired_left {bits : Std.U64} (hsig : P.signalRight = 0) (hkd : KindsNamed kd)
    (S : IpcShape ipc) (R : NotesRel t notes base.ipc.notif) (G1 : OneGen t)
    (e : capabilities.core.ipc.notify.signal t ipc notes clock c h bits = ok (.Ok (), notes', clock'))
    (r : Paired P D s0 t0 (absI kd base t ipc clock) x1)
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    ∃ k : Cap, cell t ⟨spaceV ipc c, h⟩ = some k ∧
      Paired P D s0 t0 (absI kd (sigBase base k.object.val (bits.val ||| k.badge.val)) t ipc clock')
        x1 := by
  obtain ⟨k, hk, d, -⟩ :=
    (spec_of (signal_refines P kd base t ipc notes clock c h bits hsig hkd S R G1) e).1 rfl
  exact ⟨k, hk, Paired.left_as r d hout (fun _ _ f => fresh_signal d f)⟩

theorem signal_paired_right {bits : Std.U64} (hsig : P.signalRight = 0) (hkd : KindsNamed kd)
    (S : IpcShape ipc) (R : NotesRel t notes base.ipc.notif) (G1 : OneGen t)
    (e : capabilities.core.ipc.notify.signal t ipc notes clock c h bits = ok (.Ok (), notes', clock'))
    (r : Paired P D s0 t0 x1 (absI kd base t ipc clock))
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    ∃ k : Cap, cell t ⟨spaceV ipc c, h⟩ = some k ∧
      Paired P D s0 t0 x1
        (absI kd (sigBase base k.object.val (bits.val ||| k.badge.val)) t ipc clock') := by
  obtain ⟨k, hk, d, -⟩ :=
    (spec_of (signal_refines P kd base t ipc notes clock c h bits hsig hkd S R G1) e).1 rfl
  exact ⟨k, hk, Paired.right_as r d hout (fun _ _ f => fresh_signal d f)⟩

theorem wait_paired_left {w : _} (hwait : P.waitRight = 1) (hkd : KindsNamed kd)
    (S : IpcShape ipc) (R : NotesRel t notes base.ipc.notif) (G1 : OneGen t)
    (e : capabilities.core.ipc.notify.wait t ipc notes clock c h = ok (.Ok w, notes', clock'))
    (r : Paired P D s0 t0 (absI kd base t ipc clock) x1)
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    ∃ k : Cap, cell t ⟨spaceV ipc c, h⟩ = some k ∧
      Paired P D s0 t0 (absI kd (waitBase base c.val k.object.val) t ipc clock') x1 := by
  obtain ⟨k, hk, -, d, -⟩ :=
    (spec_of (wait_refines P kd base t ipc notes clock c h hwait hkd S R G1) e).1 w rfl
  exact ⟨k, hk, Paired.left_as r d hout (fun _ _ f => fresh_wait d f)⟩

theorem wait_paired_right {w : _} (hwait : P.waitRight = 1) (hkd : KindsNamed kd)
    (S : IpcShape ipc) (R : NotesRel t notes base.ipc.notif) (G1 : OneGen t)
    (e : capabilities.core.ipc.notify.wait t ipc notes clock c h = ok (.Ok w, notes', clock'))
    (r : Paired P D s0 t0 x1 (absI kd base t ipc clock))
    (hout : ¬ D ((absI kd base t ipc clock).ipc.space c.val)) :
    ∃ k : Cap, cell t ⟨spaceV ipc c, h⟩ = some k ∧
      Paired P D s0 t0 x1 (absI kd (waitBase base c.val k.object.val) t ipc clock') := by
  obtain ⟨k, hk, -, d, -⟩ :=
    (spec_of (wait_refines P kd base t ipc notes clock c h hwait hkd S R G1) e).1 w rfl
  exact ⟨k, hk, Paired.right_as r d hout (fun _ _ f => fresh_wait d f)⟩
end

#print axioms signal_paired_left
#print axioms signal_paired_right
#print axioms wait_paired_left
#print axioms wait_paired_right

end NonosExtraction.CapCoreView
