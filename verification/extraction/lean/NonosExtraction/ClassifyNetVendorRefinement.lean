/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which driver family a network function is matched to, on the extracted code of
`src/hardware/inventory/classify_network.rs`.

The inventory decides which driver capsule a device is offered to. A function
matched to the wrong family would be handed to a driver that does not know
it. The theorems: a virtio vendor function is always the virtio family, and a
function from a vendor the table does not name is always Unknown, so it is
offered to no driver.
-/

import NonosExtraction.ModHardwareInventoryClassifyNetwork.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_inventory_classify_network

set_option linter.hashCommand false

namespace NonosExtraction.ClassifyNetVendor

/-- The vendors the table names. -/
def known (v : Nat) : Prop :=
  v = 0x1af4 ∨ v = 0x8086 ∨ v = 0x10ec ∨ v = 0x1022 ∨ v = 0x14c3 ∨ v = 0x0b48 ∨ v = 0x15ad ∨
    v = 0x1011

theorem virtio_is_virtio (subclass : Std.U8) (device : Std.U16) :
    hardware.inventory.classify_network.classify_network subclass 0x1af4#u16 device =
      ok .NetworkVirtio := rfl

/-- **An unnamed vendor is offered to no driver.** -/
theorem unknown_vendor (subclass : Std.U8) (vendor device : Std.U16) (h : ¬ known vendor.val) :
    hardware.inventory.classify_network.classify_network subclass vendor device = ok .Unknown := by
  unfold known at h
  unfold hardware.inventory.classify_network.classify_network
  split <;> first | rfl | (exfalso; apply h; decide)

#print axioms NonosExtraction.ClassifyNetVendor.virtio_is_virtio
#print axioms NonosExtraction.ClassifyNetVendor.unknown_vendor

end NonosExtraction.ClassifyNetVendor
