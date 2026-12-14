/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**Abandoning a wait keeps the owners.** `abandon_owners`: after
`outcome::abandon` (src/capabilities/core/outcome.rs), as Aeneas
extracted it, the owner vector of `Held` is the one it started with. The
call rewrites only the waits and the IPC state of the thread.
-/
import NonosExtraction.CapCoreAbandonRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

theorem abandon_owners (h h1 : Held) (tid : Std.U32)
    (e : capabilities.core.outcome.abandon h tid = ok h1) : h1.owners = h.owners := by
  unfold capabilities.core.outcome.abandon at e
  simp only [lift, bind_tc_ok] at e
  split at e
  · cases e; rfl
  · obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    cases e; rfl

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.abandon_owners
