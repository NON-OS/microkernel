/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which PCI Express registers a hotplug capsule may reach, on the extracted code
of `src/hardware/broker/acpi/slot_wire.rs`.

A capsule driving a hotplug slot names a register by number and the broker
maps it to an offset in the PCI Express capability of the port. The theorem:
`register` names only Slot Capabilities (0x14, 4 bytes), Link Status (0x12),
Slot Control (0x18) and Slot Status (0x1A), each 2 bytes, so every access falls
inside 0x12..0x1B of the capability; any other number names nothing.
-/

import NonosExtraction.ModHardwareBrokerAcpiSlotWire.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_slot_wire

set_option linter.hashCommand false

namespace NonosExtraction.SlotWireRegister

/-- **Only the slot and link registers are reachable.** -/
theorem register_within (which : Std.U64) (o : Std.U16) (w : Std.U8)
    (h : hardware.broker.acpi.slot_wire.register which = ok (some (o, w))) :
    0x12 ≤ o.val ∧ o.val + w.val ≤ 0x1C ∧ which.val ≤ 3 := by
  unfold hardware.broker.acpi.slot_wire.register at h
  split at h <;> simp only [ok.injEq, Option.some.injEq, Prod.mk.injEq, reduceCtorEq] at h <;>
    (try obtain ⟨rfl, rfl⟩ := h) <;> (try decide)

theorem register_none (which : Std.U64) (h : 3 < which.val) :
    hardware.broker.acpi.slot_wire.register which = ok none := by
  unfold hardware.broker.acpi.slot_wire.register
  split <;> first | rfl | (exfalso; revert h; decide)

#print axioms NonosExtraction.SlotWireRegister.register_within
#print axioms NonosExtraction.SlotWireRegister.register_none

end NonosExtraction.SlotWireRegister
