/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Abandoning a wait keeps the owners, the tables and the objects.
`abandon_rest`: `outcome::abandon` (src/capabilities/core/outcome.rs)
rewrites only the waits and the IPC state of `Held`.
-/
import NonosExtraction.CapCoreAbandonRefinement
open Aeneas Aeneas.Std Result
open nonos_m_capabilities_core_step
namespace NonosExtraction.CapCoreView

theorem abandon_rest (h h1 : Held) (tid : Std.U32)
    (e : capabilities.core.outcome.abandon h tid = ok h1) :
    ∃ w i, h1 = { h with waits := w, ipc := i } := by
  unfold capabilities.core.outcome.abandon at e
  simp only [lift, bind_tc_ok] at e
  split at e
  · cases e; exact ⟨h.waits, h.ipc, rfl⟩
  · obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨⟨_, _⟩, -, e⟩ := bind_ok_inv e
    obtain ⟨_, -, e⟩ := bind_ok_inv e
    cases e; exact ⟨_, _, rfl⟩

theorem abandon_owners (h h1 : Held) (tid : Std.U32)
    (e : capabilities.core.outcome.abandon h tid = ok h1) : h1.owners = h.owners := by
  obtain ⟨w, i, rfl⟩ := abandon_rest h h1 tid e; rfl

theorem abandon_tables (h h1 : Held) (tid : Std.U32)
    (e : capabilities.core.outcome.abandon h tid = ok h1) : h1.tables = h.tables := by
  obtain ⟨w, i, rfl⟩ := abandon_rest h h1 tid e; rfl

theorem abandon_objects (h h1 : Held) (tid : Std.U32)
    (e : capabilities.core.outcome.abandon h tid = ok h1) : h1.objects = h.objects := by
  obtain ⟨w, i, rfl⟩ := abandon_rest h h1 tid e; rfl

end NonosExtraction.CapCoreView

#print axioms NonosExtraction.CapCoreView.abandon_rest
#print axioms NonosExtraction.CapCoreView.abandon_owners
#print axioms NonosExtraction.CapCoreView.abandon_tables
#print axioms NonosExtraction.CapCoreView.abandon_objects
