/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

CPU protection admission for an x86 release. The host proof in
userland/kernel_proofs/tests/cpu_floor.rs checks the kernel decision table.
-/

namespace Nonos.CpuBootFloor

/-- A CR4 restriction counts when the CPU advertises and enables it. -/
def enabled (advertised readback : Bool) : Bool := advertised && readback

/-- Admission to userspace at the CPU floor. UMIP is a warning. -/
def admits (release smep smap : Bool) : Bool := !release || (smep && smap)

/-- Each required restriction must be advertised and enabled. -/
theorem release_requires_advertised_and_enabled
    (smepCpuid smepCr4 smapCpuid smapCr4 : Bool) :
    admits true (enabled smepCpuid smepCr4) (enabled smapCpuid smapCr4) = true ↔
      smepCpuid = true ∧ smepCr4 = true ∧ smapCpuid = true ∧ smapCr4 = true := by
  cases smepCpuid <;> cases smepCr4 <;> cases smapCpuid <;> cases smapCr4 <;>
    decide

/-- Development images can still exercise older processor models. -/
theorem development_admits (smep smap : Bool) : admits false smep smap = true := by
  rfl

end Nonos.CpuBootFloor
