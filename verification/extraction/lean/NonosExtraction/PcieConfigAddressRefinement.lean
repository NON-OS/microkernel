/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where the configuration space of a PCIe function sits, on the extracted code of
`src/arch/x86_64/acpi/data/pcie.rs`.

The MCFG table gives each segment an ECAM window whose base is the address of
bus 0. A function 4 KiB of configuration space is at base + bus·2²⁰ +
device·2¹⁵ + function·2¹², and a register inside it at that plus its offset.
The theorems: `config_address` gives exactly that address for a bus inside
the segment range and a device, function and offset inside theirs; it gives
nothing for anything outside them; and two different registers never share an
address, so a write meant for one function cannot land in another space.

The address is computed with checked arithmetic, so the first theorem asks that
it fit in 64 bits. A segment whose base leaves no room for its buses would
panic on the add rather than wrap.
-/

import NonosExtraction.ModArchX8664AcpiDataPcie.Funs

open Aeneas Aeneas.Std Result
open nonos_m_arch_x86_64_acpi_data_pcie

set_option linter.hashCommand false

namespace NonosExtraction.PcieConfigAddress

/-- The ECAM address of a register, as the specification writes it. -/
def ecam (base bus device function offset : Nat) : Nat :=
  base + bus * 2 ^ 20 + device * 2 ^ 15 + function * 2 ^ 12 + offset

private theorem max64 : UScalar.max .U64 = 2 ^ 64 - 1 := by
  rw [UScalar.max_UScalarTy_U64_eq, U64.max_eq]; rfl

private theorem cast64 {ty : UScalarTy} (x : UScalar ty) (h : x.val < 2 ^ 64) :
    (UScalar.cast .U64 x).val = x.val := by
  rw [UScalar.cast_val_eq]; apply Nat.mod_eq_of_lt; simpa [UScalarTy.numBits] using h

private theorem shl (x : Std.U64) (s : Std.I32) (n : Nat) (hn : IScalar.toNat s = n)
    (h0 : 0 ≤ s.val) (h1 : s.val < 64) (hfit : x.val * 2 ^ n < 2 ^ 64) :
    ∃ r, x <<< s = ok r ∧ r.val = x.val * 2 ^ n := by
  obtain ⟨r, hr, hrv, -⟩ := WP.spec_imp_exists (U64.ShiftLeft_IScalar_spec x s h0 h1)
  have h64 : U64.size = 2 ^ 64 := by rw [Std.U64.size_def, Std.U64.numBits_def]; rfl
  refine ⟨r, hr, ?_⟩
  rw [hrv, hn, Nat.shiftLeft_eq, h64]; exact Nat.mod_eq_of_lt hfit

private theorem add (x y : Std.U64) (h : x.val + y.val < 2 ^ 64) :
    ∃ r, x + y = ok r ∧ r.val = x.val + y.val := by
  obtain ⟨r, hr, hrv⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := x) (y := y) (by rw [max64]; omega))
  exact ⟨r, hr, hrv⟩

/-- **A register inside the segment is at its ECAM address.** -/
theorem config_address_is_ecam (seg : arch.x86_64.acpi.data.pcie.PcieSegment)
    (bus device function : Std.U8) (offset : Std.U16)
    (hlo : seg.start_bus.val ≤ bus.val) (hhi : bus.val ≤ seg.end_bus.val)
    (hd : device.val < 32) (hf : function.val < 8) (ho : offset.val < 4096)
    (hfit : ecam seg.base_address.val bus.val device.val function.val offset.val < 2 ^ 64) :
    ∃ r, arch.x86_64.acpi.data.pcie.PcieSegment.config_address seg bus device function offset = ok (some r) ∧
      r.val = ecam seg.base_address.val bus.val device.val function.val offset.val := by
  unfold ecam at hfit
  have hb8 : bus.val < 256 := bus.bv.isLt
  have cb := cast64 bus (by omega)
  have cd := cast64 device (by omega)
  have cf := cast64 function (by omega)
  have co := cast64 offset (by omega)
  obtain ⟨i1, h1, v1⟩ := shl (UScalar.cast .U64 bus) 20#i32 20 rfl (by decide) (by decide)
    (by rw [cb]; omega)
  obtain ⟨i2, h2, v2⟩ := add seg.base_address i1 (by rw [v1, cb]; omega)
  obtain ⟨i4, h4, v4⟩ := shl (UScalar.cast .U64 device) 15#i32 15 rfl (by decide) (by decide)
    (by rw [cd]; omega)
  obtain ⟨i5, h5, v5⟩ := add i2 i4 (by rw [v2, v1, v4, cb, cd]; omega)
  obtain ⟨i7, h7, v7⟩ := shl (UScalar.cast .U64 function) 12#i32 12 rfl (by decide) (by decide)
    (by rw [cf]; omega)
  obtain ⟨i8, h8, v8⟩ := add i5 i7 (by rw [v5, v2, v1, v4, v7, cb, cd, cf]; omega)
  obtain ⟨a, ha, va⟩ := add i8 (UScalar.cast .U64 offset)
    (by rw [v8, v5, v2, v1, v4, v7, cb, cd, cf, co]; omega)
  have nlo : ¬ bus < seg.start_bus := fun e => by
    have := (UScalar.lt_equiv bus seg.start_bus).1 e; omega
  have nhi : ¬ bus > seg.end_bus := fun e => by
    have := (UScalar.lt_equiv seg.end_bus bus).1 e; omega
  have nd : ¬ device >= 32#u8 := fun e => by
    have := (UScalar.le_equiv 32#u8 device).1 e; simp at this; omega
  have nf : ¬ function >= 8#u8 := fun e => by
    have := (UScalar.le_equiv 8#u8 function).1 e; simp at this; omega
  have no : ¬ offset >= 4096#u16 := fun e => by
    have := (UScalar.le_equiv 4096#u16 offset).1 e; simp at this; omega
  refine ⟨a, ?_, ?_⟩
  · unfold arch.x86_64.acpi.data.pcie.PcieSegment.config_address
    simp only [nlo, nhi, nd, nf, no, if_false, lift, bind_tc_ok, h1, h2, h4, h5, h7, h8, ha]
  · rw [va, v8, v5, v2, v1, v4, v7, cb, cd, cf, co]; rfl

/-- A bus outside the segment, or a device, function or offset out of range,
    has no address. -/
theorem config_address_outside (seg : arch.x86_64.acpi.data.pcie.PcieSegment)
    (bus device function : Std.U8) (offset : Std.U16)
    (h : bus.val < seg.start_bus.val ∨ seg.end_bus.val < bus.val ∨ 32 ≤ device.val ∨
      8 ≤ function.val ∨ 4096 ≤ offset.val) :
    arch.x86_64.acpi.data.pcie.PcieSegment.config_address seg bus device function offset = ok none := by
  unfold arch.x86_64.acpi.data.pcie.PcieSegment.config_address
  by_cases hlo : bus < seg.start_bus
  · simp only [hlo, if_true]
  by_cases hhi : bus > seg.end_bus
  · simp only [hlo, hhi, if_true, if_false]
  have a := mt (UScalar.lt_equiv bus seg.start_bus).2 hlo
  have b := mt (UScalar.lt_equiv seg.end_bus bus).2 hhi
  by_cases hd : device >= 32#u8
  · simp only [hlo, hhi, hd, if_true, if_false]
  by_cases hf : function >= 8#u8
  · simp only [hlo, hhi, hd, hf, if_true, if_false]
  have hd' := mt (UScalar.le_equiv 32#u8 device).2 hd
  have hf' := mt (UScalar.le_equiv 8#u8 function).2 hf
  have ho : offset >= 4096#u16 := by
    apply (UScalar.le_equiv 4096#u16 offset).2; simp at hd' hf' ⊢; omega
  simp only [hlo, hhi, hd, hf, ho, if_true, if_false]

/-- **Different registers have different addresses.** -/
theorem ecam_injective (base b1 d1 f1 o1 b2 d2 f2 o2 : Nat)
    (hd1 : d1 < 32) (hf1 : f1 < 8) (ho1 : o1 < 4096)
    (hd2 : d2 < 32) (hf2 : f2 < 8) (ho2 : o2 < 4096)
    (h : ecam base b1 d1 f1 o1 = ecam base b2 d2 f2 o2) :
    b1 = b2 ∧ d1 = d2 ∧ f1 = f2 ∧ o1 = o2 := by
  unfold ecam at h; omega

#print axioms NonosExtraction.PcieConfigAddress.config_address_is_ecam
#print axioms NonosExtraction.PcieConfigAddress.config_address_outside
#print axioms NonosExtraction.PcieConfigAddress.ecam_injective

end NonosExtraction.PcieConfigAddress
