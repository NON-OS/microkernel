/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which driver family a serial-bus function is matched to, on the extracted
code of `src/hardware/inventory/classify_serial_bus.rs`.

The theorems: a USB controller (subclass 3) is matched by its programming
interface exactly, xHCI 0x30, EHCI 0x20, OHCI 0x10, UHCI 0x00, and any other
interface is Unknown; an SMBus controller (subclass 5) is the SMBus family
only from Intel and I2C otherwise; and any other subclass is Unknown, offered
to no driver.
-/

import NonosExtraction.ModHardwareInventoryClassifySerialBus.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_inventory_classify_serial_bus

set_option linter.hashCommand false

namespace NonosExtraction.ClassifySerial

open hardware.inventory.family

/-- The USB family for a programming interface. -/
def usb (p : Nat) : HardwareFamily :=
  if p = 0x30 then .UsbXhci else if p = 0x20 then .UsbEhci
  else if p = 0x10 then .UsbOhci else if p = 0 then .UsbUhci else .Unknown

/-- **A USB controller is matched by its programming interface exactly.** -/
theorem usb_by_progif (progif : Std.U8) (vendor : Std.U16) :
    hardware.inventory.classify_serial_bus.classify_serial_bus 3#u8 progif vendor =
      ok (usb progif.val) := by
  unfold hardware.inventory.classify_serial_bus.classify_serial_bus usb
  split
  all_goals (try (exfalso; rename_i h; revert h; decide))
  all_goals (try (exfalso; rename_i a _; exact a rfl))
  split <;> (try rfl) <;> rename_i h0 h1 h2 h3 <;>
    simp [show progif.val ≠ 0x30 from fun e => h0 (UScalar.eq_of_val_eq (by rw [e]; rfl)),
      show progif.val ≠ 0x20 from fun e => h1 (UScalar.eq_of_val_eq (by rw [e]; rfl)),
      show progif.val ≠ 0x10 from fun e => h2 (UScalar.eq_of_val_eq (by rw [e]; rfl)),
      show progif.val ≠ 0 from fun e => h3 (UScalar.eq_of_val_eq (by rw [e]; rfl))]

/-- **An SMBus controller is SMBus only from Intel.** -/
theorem smbus_only_intel (progif : Std.U8) (vendor : Std.U16) :
    hardware.inventory.classify_serial_bus.classify_serial_bus 5#u8 progif vendor =
      ok (if vendor.val = 0x8086 then .SerialSmbus else .SerialI2c) := by
  unfold hardware.inventory.classify_serial_bus.classify_serial_bus
  have hI : hardware.inventory.classify_serial_bus.INTEL.val = 0x8086 := by
    unfold hardware.inventory.classify_serial_bus.INTEL; rfl
  split
  all_goals (try (exfalso; rename_i h; revert h; decide))
  by_cases h : vendor.val = 0x8086
  · have : vendor = hardware.inventory.classify_serial_bus.INTEL :=
      UScalar.eq_of_val_eq (by rw [h, hI])
    simp [this, hI]
  · have : vendor ≠ hardware.inventory.classify_serial_bus.INTEL := fun e => h (by rw [e, hI])
    simp [this, h]

/-- **Any other subclass is offered to no driver.** -/
theorem other_unknown (subclass progif : Std.U8) (vendor : Std.U16)
    (h : subclass.val ≠ 3 ∧ subclass.val ≠ 5) :
    hardware.inventory.classify_serial_bus.classify_serial_bus subclass progif vendor =
      ok .Unknown := by
  unfold hardware.inventory.classify_serial_bus.classify_serial_bus
  split
  · exact absurd rfl h.1
  · exact absurd rfl h.2
  · rfl

#print axioms NonosExtraction.ClassifySerial.usb_by_progif
#print axioms NonosExtraction.ClassifySerial.smbus_only_intel
#print axioms NonosExtraction.ClassifySerial.other_unknown

end NonosExtraction.ClassifySerial
