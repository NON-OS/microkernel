/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Every run of core entries from the booted kernel stays inside the reachable
states of the specification, with its invariants holding throughout: the
start `runs_reachable` asks for is `boot_ready` and `boot_reachable`.
-/
import NonosExtraction.BootReadyRefinement
import NonosExtraction.CapCoreLifeRunsRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.SpaceMember
open NonosExtraction.CapCoreView

/-- Every state a run of core entries reaches from `Held::new` and the
    `open` of init is `Ready`, abstracts to a reachable state, and meets
    `Inv`, `IpcInv` and `SpaceInv`. -/
theorem boot_runs (P : Formal.Cap.Plat) (kd : Std.U8 → Formal.Cap.Kind) (e n key : Std.Usize)
    (mask : Std.U64) (capacity : Std.Usize) (h0 h1 h' : Held) (b' : Formal.Cap.St)
    (h64 : System.Platform.numBits = 64) (hslots : P.slots = 4096) (hkd : KindsNamed kd)
    (hn : capabilities.core.life.Held.new e n = ok h0)
    (ho : capabilities.core.life.open h0 1#u32 key mask capacity = ok h1)
    (hm : mask.val = P.ceiling) (r : Runs P kd (Formal.Cap.init P) h1 b' h') :
    Ready P kd b' (tabs h') h'.ipc ∧
      Formal.Cap.Reachable P (absI kd b' (tabs h') h'.ipc h'.clock) ∧
      Formal.Cap.Inv P (absI kd b' (tabs h') h'.ipc h'.clock) ∧
      Formal.Cap.IpcInv P (absI kd b' (tabs h') h'.ipc h'.clock) ∧
      Formal.Cap.SpaceInv (absI kd b' (tabs h') h'.ipc h'.clock) := by
  have R := boot_ready P kd e n key mask capacity h0 h1 h64 hn ho
  have hr := boot_reachable P kd e n key mask capacity h0 h1 h64 hn ho hm
  exact ⟨(runs_reachable P kd _ h1 b' h' h64 hslots hkd R hr r).1,
    (runs_reachable P kd _ h1 b' h' h64 hslots hkd R hr r).2,
    runs_inv P kd _ h1 b' h' h64 hslots hkd R hr r⟩

#print axioms NonosExtraction.SpaceMember.boot_runs
end NonosExtraction.SpaceMember
