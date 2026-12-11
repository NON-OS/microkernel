/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When a driver may hand USB ports from EHCI to xHCI, on the extracted code of
`src/hardware/broker/pci/quirk_bits/xhci_route.rs`.

On the Intel chipsets that switch ports between controllers, the xHCI
driver writes the routing registers XUSB2PR (0xD0) and USB3_PSSEN (0xD8). If
the EHCI driver of another capsule holds the ports, a switch would take its devices
from under it. The theorem: when the EHCI side is claimed, no routing write is
opened at all, whatever the function and offset.
-/

import NonosExtraction.ModHardwareBrokerPciQuirkBitsWritable.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_pci_quirk_bits_writable

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.XhciRoute

private theorem any_ok (d : Std.U16) (l : List Std.U16) :
    ∃ b, List.anyM (liftFun2 core.cmp.impls.PartialEqU16.eq d) l = ok b := by
  induction l with
  | nil => exact ⟨false, rfl⟩
  | cons x xs ih =>
    obtain ⟨b, hb⟩ := ih
    by_cases e : core.cmp.impls.PartialEqU16.eq d x = true
    · exact ⟨true, by simp [List.anyM, liftFun2, e]; rfl⟩
    · exact ⟨b, by simp [List.anyM, liftFun2, e, hb]⟩

/-- **Ports the EHCI holds of another capsule are never routed away.** -/
theorem claimed_never_routed (id : hardware.broker.pci.quirk_bits.ident.Ident) (offset : Std.U32)
    (h : id.route.ehci_claimed = true) :
    hardware.broker.pci.quirk_bits.xhci_route.xhci_route id offset = ok none := by
  unfold hardware.broker.pci.quirk_bits.xhci_route.xhci_route
  simp [h, core.slice.Slice.contains, Array.to_slice,
    hardware.broker.pci.quirk_bits.xhci_route.SWITCHABLE]
  obtain ⟨b, hb⟩ := any_ok id.device
    (Array.make 4#usize [7729#u16, 35889#u16, 39985#u16, 40113#u16]
      hardware.broker.pci.quirk_bits.xhci_route.SWITCHABLE._proof_6).val
  iterate 16 (all_goals (try (first
    | rfl
    | (rw [hb])
    | (simp only [lift, bind_tc_ok])
    | split)))

#print axioms NonosExtraction.XhciRoute.claimed_never_routed

end NonosExtraction.XhciRoute
