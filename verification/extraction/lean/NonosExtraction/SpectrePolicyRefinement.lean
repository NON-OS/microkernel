/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The two decisions of the speculation mitigations that src/security/hardening/
spectre_mitigations/policy.rs makes from plain inputs: when a context switch
takes the indirect branch prediction barrier, and when kernel entry rewrites
SPEC_CTRL. Each is held to its exact value. The MSR writes that follow a
decision are inline assembly, outside the extraction.
-/

import NonosExtraction.ModSecurityHardeningSpectreMitigationsPolicy.Funs

open Aeneas Aeneas.Std Result
open nonos_m_security_hardening_spectre_mitigations_policy

set_option linter.hashCommand false

namespace NonosExtraction.SpectrePolicy

/-- On a CPU with IBPB, a switch takes the barrier exactly when the thread
    group changes; without IBPB it never does. -/
theorem barrier_on_switch_is_a_group_change (has_ibpb : Bool) (prev next : Std.U32) :
    security.hardening.spectre_mitigations.policy.barrier_on_switch has_ibpb prev next =
      ok (has_ibpb && prev != next) := by
  cases has_ibpb <;> simp [security.hardening.spectre_mitigations.policy.barrier_on_switch]

/-- A switch between two processes on a CPU with IBPB takes the barrier. -/
theorem a_switch_between_processes_takes_the_barrier (prev next : Std.U32) (h : prev ≠ next) :
    security.hardening.spectre_mitigations.policy.barrier_on_switch true prev next = ok true := by
  simp [security.hardening.spectre_mitigations.policy.barrier_on_switch, h]

/-- Threads of one process share an address space: a switch between them
    takes no barrier. -/
theorem a_switch_within_a_process_takes_none (has_ibpb : Bool) (g : Std.U32) :
    security.hardening.spectre_mitigations.policy.barrier_on_switch has_ibpb g g = ok false := by
  cases has_ibpb <;> simp [security.hardening.spectre_mitigations.policy.barrier_on_switch]

/-- Kernel entry rewrites SPEC_CTRL exactly on a CPU with IBRS and without
    enhanced IBRS, which, set once at boot, already covers every entry. -/
theorem rewrite_on_entry_is_ibrs_without_enhanced (ibrs enhanced : Bool) :
    security.hardening.spectre_mitigations.policy.rewrite_on_entry ibrs enhanced =
      ok (ibrs && !enhanced) := by
  cases ibrs <;> simp [security.hardening.spectre_mitigations.policy.rewrite_on_entry]

/-! ### Axiom profile -/

#print axioms NonosExtraction.SpectrePolicy.barrier_on_switch_is_a_group_change
#print axioms NonosExtraction.SpectrePolicy.a_switch_between_processes_takes_the_barrier
#print axioms NonosExtraction.SpectrePolicy.a_switch_within_a_process_takes_none
#print axioms NonosExtraction.SpectrePolicy.rewrite_on_entry_is_ibrs_without_enhanced

end NonosExtraction.SpectrePolicy
