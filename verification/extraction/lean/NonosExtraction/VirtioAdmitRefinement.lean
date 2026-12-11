/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which virtio devices the broker admits, on the extracted code of
`src/hardware/broker/confine/virtio_rule.rs`.

A virtio device that has not negotiated VIRTIO_F_ACCESS_PLATFORM may treat the
addresses a driver gives it as physical and so bypass the IOMMU. The theorem:
`admitted` passes every device that is not virtio (vendor 0x1AF4, device ids
0x1000 to 0x107F), and a virtio device only when it is a modern one (0x1040 to
0x107F) and its ACCESS_PLATFORM bit was read as set. A transitional device,
or one whose feature bit could not be read, is refused. `RangeInclusive`
`contains` and `Option` `eq` are the definitions in
`NonosExtraction.Std.External`. It never fails.
-/

import NonosExtraction.ModHardwareBrokerConfineVirtioRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_confine_virtio_rule

set_option linter.hashCommand false

namespace NonosExtraction.VirtioAdmit

private theorem contains_range (lo hi d : Std.U16) :
    core.ops.range.RangeInclusive.contains core.cmp.PartialOrdU16 core.cmp.PartialOrdU16
      core.cmp.PartialOrdU16 ⟨lo, hi, false⟩ d = ok (decide (lo.val ≤ d.val ∧ d.val ≤ hi.val)) := by
  simp only [core.ops.range.RangeInclusive.contains, liftFun2,
    core.cmp.impls.PartialOrdU16.le, bind_tc_ok, Bool.false_eq_true, if_false]
  by_cases h1 : lo.val ≤ d.val <;> simp [h1]

private theorem trans_r : hardware.broker.confine.virtio_rule.TRANSITIONAL =
    ok ⟨4096#u16, 4159#u16, false⟩ := by
  unfold hardware.broker.confine.virtio_rule.TRANSITIONAL; rfl

private theorem modern_r : hardware.broker.confine.virtio_rule.MODERN =
    ok ⟨4160#u16, 4223#u16, false⟩ := by
  unfold hardware.broker.confine.virtio_rule.MODERN; rfl

private theorem opt_eq (ap : Option Bool) :
    core.option.Option.Insts.CoreCmpPartialEqOption.eq core.cmp.PartialEqBool ap (some true) =
      ok (decide (ap = some true)) := by
  cases ap with
  | none => rfl
  | some b => cases b <;> rfl

/-- **A virtio device is admitted only if modern and behind the IOMMU.** -/
theorem admitted_is_the_rule (vendor device : Std.U16) (ap : Option Bool) :
    hardware.broker.confine.virtio_rule.admitted vendor device ap =
      ok (decide (vendor.val ≠ 0x1AF4 ∨ ¬ (4096 ≤ device.val ∧ device.val ≤ 4223) ∨
        (4160 ≤ device.val ∧ device.val ≤ 4223 ∧ ap = some true))) := by
  have hv : hardware.broker.confine.virtio_rule.VIRTIO_VENDOR.val = 0x1AF4 := by
    unfold hardware.broker.confine.virtio_rule.VIRTIO_VENDOR; rfl
  unfold hardware.broker.confine.virtio_rule.admitted
  simp only [trans_r, modern_r, contains_range, opt_eq, bind_tc_ok,
    show (4096#u16 : Std.U16).val = 4096 from rfl, show (4159#u16 : Std.U16).val = 4159 from rfl,
    show (4160#u16 : Std.U16).val = 4160 from rfl, show (4223#u16 : Std.U16).val = 4223 from rfl]
  by_cases h : vendor = hardware.broker.confine.virtio_rule.VIRTIO_VENDOR
  · have hvv : vendor.val = 0x1AF4 := by rw [h, hv]
    simp only [h, bne_self_eq_false, Bool.false_eq_true, if_false]
    by_cases a : 4096 ≤ device.val <;> by_cases b : device.val ≤ 4159 <;>
      by_cases c : 4160 ≤ device.val <;> by_cases e : device.val ≤ 4223 <;>
      simp [a, b, c, e] <;> omega
  · have hvv : vendor.val ≠ 0x1AF4 := fun e => h (UScalar.eq_of_val_eq (by rw [e, hv]))
    simp [h, hvv]

/-- A modern virtio device: vendor 0x1AF4, device 0x1040 to 0x107F. -/
theorem is_modern_virtio_is_the_rule (vendor device : Std.U16) :
    hardware.broker.confine.virtio_rule.is_modern_virtio vendor device =
      ok (decide (vendor.val = 0x1AF4 ∧ 4160 ≤ device.val ∧ device.val ≤ 4223)) := by
  have hv : hardware.broker.confine.virtio_rule.VIRTIO_VENDOR.val = 0x1AF4 := by
    unfold hardware.broker.confine.virtio_rule.VIRTIO_VENDOR; rfl
  unfold hardware.broker.confine.virtio_rule.is_modern_virtio
  by_cases h : vendor = hardware.broker.confine.virtio_rule.VIRTIO_VENDOR
  · simp only [h, if_true, modern_r, contains_range, bind_tc_ok,
      show (4160#u16 : Std.U16).val = 4160 from rfl, show (4223#u16 : Std.U16).val = 4223 from rfl]
    simp [hv]
  · have hvv : vendor.val ≠ 0x1AF4 := fun e => h (UScalar.eq_of_val_eq (by rw [e, hv]))
    simp [h, hvv]

#print axioms NonosExtraction.VirtioAdmit.admitted_is_the_rule
#print axioms NonosExtraction.VirtioAdmit.is_modern_virtio_is_the_rule

end NonosExtraction.VirtioAdmit
