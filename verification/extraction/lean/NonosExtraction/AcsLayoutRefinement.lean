/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the broker reads the ACS of a function controls, on the extracted code of
`src/hardware/broker/confine/acs_layout.rs`.

Whether a device can reach its peers without the IOMMU seeing it is read from
its Access Control Services capability. Some Intel PCH root ports keep those
controls in a nonstandard dword, and Intel root-complex endpoints on bus 0
redirect by design. Reading a standard port as one of those would report
isolation it does not have. The theorems: `spt_root_port` is exactly the
listed Sunrise Point and Union Point root-port ranges; and `layout` gives the
nonstandard dword only to an Intel root port in those ranges, counts as
redirecting only an Intel root-complex endpoint on bus 0, and reads every other
function, every non-Intel one included, the standard way.
-/

import NonosExtraction.ModHardwareBrokerConfineAcsLayout.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_acs_layout

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.AcsLayout

/-- The root-port device ids the PCH datasheets list. -/
def listed (d : Nat) : Prop :=
  (0xA110 ≤ d ∧ d ≤ 0xA11F) ∨ (0xA167 ≤ d ∧ d ≤ 0xA16A) ∨ (0xA290 ≤ d ∧ d ≤ 0xA29F) ∨
    (0xA2E7 ≤ d ∧ d ≤ 0xA2EE) ∨ (0x9D10 ≤ d ∧ d ≤ 0x9D1B)

instance (d : Nat) : Decidable (listed d) := by unfold listed; infer_instance

/-- **The quirk covers exactly the listed root ports.** -/
theorem spt_root_port_is_listed (device : Std.U16) :
    hardware.broker.confine.acs_layout.spt_root_port device = ok (decide (listed device.val)) := by
  unfold hardware.broker.confine.acs_layout.spt_root_port listed
  simp only [UScalar.le_equiv]
  split_ifs <;> simp_all

/-- **A function that is not Intel is read the standard way.** -/
theorem non_intel_standard (vendor device : Std.U16) (kind : Option Std.U8) (bus : Std.U8)
    (h : vendor.val ≠ 0x8086) :
    hardware.broker.confine.acs_layout.layout vendor device kind bus = ok .Standard := by
  have hv : vendor ≠ hardware.broker.confine.acs_layout.INTEL := fun e => h (by
    rw [e]; unfold hardware.broker.confine.acs_layout.INTEL; rfl)
  unfold hardware.broker.confine.acs_layout.layout
  split
  · rfl
  · split <;> simp [hv]

/-- **Only a listed Intel root port gets the nonstandard dword; only an Intel
    endpoint on bus 0 counts as redirecting.** -/
theorem layout_special (vendor device : Std.U16) (kind : Option Std.U8) (bus : Std.U8)
    (l : hardware.broker.confine.acs_layout.Layout)
    (hl : hardware.broker.confine.acs_layout.layout vendor device kind bus = ok l) :
    (l = .SptDword → vendor.val = 0x8086 ∧ kind = some 4#u8 ∧ listed device.val) ∧
      (l = .Rciep → vendor.val = 0x8086 ∧ kind = some 9#u8 ∧ bus.val = 0) := by
  unfold hardware.broker.confine.acs_layout.layout at hl
  rw [show hardware.broker.confine.acs_layout.spt_root_port device = _ from
    spt_root_port_is_listed device] at hl
  have hI : hardware.broker.confine.acs_layout.INTEL.val = 32902 := by
    unfold hardware.broker.confine.acs_layout.INTEL; rfl
  split at hl
  · simp at hl; subst hl; simp
  · by_cases hd : listed device.val <;>
      split at hl <;> (try split_ifs at hl) <;> simp [hd] at hl <;> subst hl <;> simp_all <;> rfl

#print axioms NonosExtraction.AcsLayout.spt_root_port_is_listed
#print axioms NonosExtraction.AcsLayout.non_intel_standard
#print axioms NonosExtraction.AcsLayout.layout_special

end NonosExtraction.AcsLayout
