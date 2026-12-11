/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The code of the hypervisor memo, on the extracted code of
`src/arch/x86_64/hypervisor/vendor.rs` as `hypervisor/state.rs` reaches it.

The boot path records the vendor it found as a one-byte code and later reads it
back with `from_code`. The theorem: only code 0 reads as bare metal, and every
code past the table reads as `Unknown`, so a corrupted memo never switches a
guest paravirtual paths off into the paths that assume real hardware. It
never fails.
-/

import NonosExtraction.ModArchX8664HypervisorState.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_hypervisor_state

set_option linter.hashCommand false

namespace NonosExtraction.HypervisorCode

/-- **Only code 0 is bare metal; anything past the table is unknown.** -/
theorem from_code_is_safe (code : Std.U8) :
    ∃ h, arch.x86_64.hypervisor.vendor.Hypervisor.from_code code = ok h ∧
      (h = .None ↔ code.val = 0) ∧ (9 < code.val → h = .Unknown) := by
  unfold arch.x86_64.hypervisor.vendor.Hypervisor.from_code
  split
  all_goals first
    | exact ⟨_, rfl, by simp; decide, fun h => absurd h (by decide)⟩
    | skip
  rename_i n0 n1 n2 n3 n4 n5 n6 n7 n8 n9
  have v0 : code.val ≠ 0 := fun e => n0 (UScalar.eq_of_val_eq (by rw [e]; rfl))
  exact ⟨_, rfl, by simp [v0], fun _ => rfl⟩

#print axioms NonosExtraction.HypervisorCode.from_code_is_safe

end NonosExtraction.HypervisorCode
