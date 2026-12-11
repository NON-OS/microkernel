/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which configuration writes the AML of the firmware may make to a PCI bridge, on the
extracted code of `src/hardware/broker/acpi/rule/bridge.rs`.

A bridge BARs, bus numbers and windows (bytes 0x10 to 0x2F) decide which
devices sit behind it and where its own registers decode. AML that rewrote them
could move a device out from behind the port that confines it. The theorems:
any nonempty AML write to a bridge (header type 1 or 2) that touches a byte of
that range is refused, whatever its value, and a write to a function that is
not a bridge is never refused by this rule.
-/

import NonosExtraction.ModHardwareBrokerAcpiRuleBridge.Funs
import NonosExtraction.Bits

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_acpi_rule_bridge

set_option linter.hashCommand false

namespace NonosExtraction.BridgeRouting

/-- **No AML write reaches a bridge routing registers.** -/
theorem routing_refused (header : Std.U8) (at1 : Std.U16) (width : Std.U8) (value : Std.U32)
    (command control : Std.U16) (hb : header.val % 128 = 1 ∨ header.val % 128 = 2)
    (hw0 : 0 < width.val) (hlo : at1.val < 0x30) (hhi : 0x10 < at1.val + width.val) :
    hardware.broker.acpi.rule.bridge.bridge_write header at1 width value command control =
      ok (.Err .Bridge) := by
  have hm : (header &&& 127#u8).val = header.val % 128 := Bits.land_low_mask header _ 7 rfl
  have hw : width.val < 256 := width.bv.isLt
  have hwv : (core.convert.num.FromU16U8.from width).val = width.val :=
    core.convert.num.FromU16U8.from_val_eq width
  have hs : (core.num.U16.saturating_add at1 (core.convert.num.FromU16U8.from width)).val =
      at1.val + width.val := by
    show (BitVec.ofNat _ (Min.min (UScalar.max .U16) _)).toNat = _
    rw [BitVec.toNat_ofNat, hwv, UScalar.max_UScalarTy_U16_eq, U16.max_eq]
    simp only [UScalarTy.numBits]
    have : at1.val + width.val ≤ 65535 := by omega
    rw [Nat.min_eq_right (by simpa using this)]
    exact Nat.mod_eq_of_lt (by omega)
  have hs' : (core.num.U16.saturating_add at1 (core.convert.num.FromU16U8.from width)).bv.toNat =
      at1.bv.toNat + width.bv.toNat := hs
  have hwv' : (core.convert.num.FromU16U8.from width).bv.toNat = width.bv.toNat := hwv
  unfold hardware.broker.acpi.rule.bridge.bridge_write
  simp only [lift, bind_tc_ok, hardware.broker.acpi.rule.bridge.ROUTING,
    hardware.broker.acpi.rule.bridge.BARS,
    hardware.broker.acpi.rule.bridge.bridge_write.closure.Insts.CoreOpsFunctionFnTuplePairU16U16Bool.call]
  split
  · simp only [bind_tc_ok, if_true]
    by_cases hb1 : at1.val < 24
    · simp [hb1, hs, hhi]
    · simp [hb1, hs, show at1.val < 48 by omega, show 24 < at1.val + width.val by omega]
  · simp only [bind_tc_ok, if_true]
    by_cases hb1 : at1.val < 24
    · simp [hb1, hs, hhi]
    · simp [hb1, hs, show at1.val < 48 by omega, show 24 < at1.val + width.val by omega]
  · rename_i h1 h2
    exfalso
    rcases hb with hb | hb
    · exact h1 (UScalar.eq_of_val_eq (by rw [hm, hb]; rfl))
    · exact h2 (UScalar.eq_of_val_eq (by rw [hm, hb]; rfl))

/-- A function that is not a bridge is never refused by this rule. -/
theorem not_a_bridge (header : Std.U8) (at1 : Std.U16) (width : Std.U8) (value : Std.U32)
    (command control : Std.U16) (hb : header.val % 128 ≠ 1 ∧ header.val % 128 ≠ 2) :
    hardware.broker.acpi.rule.bridge.bridge_write header at1 width value command control =
      ok (.Ok ()) := by
  have hm : (header &&& 127#u8).val = header.val % 128 := Bits.land_low_mask header _ 7 rfl
  unfold hardware.broker.acpi.rule.bridge.bridge_write
  simp only [lift, bind_tc_ok]
  split
  · rename_i h; exact absurd (by rw [← hm, h]; rfl) hb.1
  · rename_i h; exact absurd (by rw [← hm, h]; rfl) hb.2
  · simp

#print axioms NonosExtraction.BridgeRouting.routing_refused
#print axioms NonosExtraction.BridgeRouting.not_a_bridge

end NonosExtraction.BridgeRouting
