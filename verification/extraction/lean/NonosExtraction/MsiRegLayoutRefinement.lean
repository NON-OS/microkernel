/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Where the registers of an MSI capability sit, on the extracted code of
`src/hardware/broker/irq/bind/msi_layout.rs`.

The broker programs a device MSI address and data registers itself. An
offset off by four would write the vector into the address, or the address
into the mask. The theorem: for a capability in the standard configuration
space, `layout` puts Message Control at +2, Message Address at +4, the upper
address at +8 only for a 64-bit capability, Message Data at +8 or +0xC, and the
mask four bytes past the data only when the function has per-vector masking,
as PCI Local Bus 3.0, 6.8.1 lays them out.
-/

import NonosExtraction.ModHardwareBrokerIrqBindMsiLayout.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_irq_bind_msi_layout

set_option linter.hashCommand false

namespace NonosExtraction.MsiRegLayout

private theorem add16 (x k : Std.U16) (h : x.val + k.val ≤ 65535) :
    ∃ z, x + k = ok z ∧ z.val = x.val + k.val := by
  obtain ⟨z, hz, hv⟩ := WP.spec_imp_exists (UScalar.add_spec (x := x) (y := k)
    (by rw [UScalar.max_UScalarTy_U16_eq, U16.max_eq]; exact h))
  exact ⟨z, hz, hv⟩

/-- **The MSI registers are at their specified offsets.** -/
theorem layout_offsets (cap : Std.U16) (is64 pvm : Bool) (hc : cap.val ≤ 0xFF) :
    ∃ l, hardware.broker.irq.bind.msi_layout.layout cap is64 pvm = ok l ∧
      l.control.val = cap.val + 2 ∧ l.address_lo.val = cap.val + 4 ∧
      (∀ a, l.address_hi = some a → is64 = true ∧ a.val = cap.val + 8) ∧
      (is64 = true → l.address_hi.isSome) ∧
      l.data.val = cap.val + (if is64 then 0xC else 8) ∧
      (∀ m, l.mask = some m → pvm = true ∧ m.val = l.data.val + 4) ∧
      (pvm = true → l.mask.isSome) := by
  obtain ⟨c2, h2, v2⟩ := add16 cap 2#u16 (by simp; omega)
  obtain ⟨c4, h4, v4⟩ := add16 cap 4#u16 (by simp; omega)
  obtain ⟨c8, h8, v8⟩ := add16 cap 8#u16 (by simp; omega)
  obtain ⟨c12, h12, v12⟩ := add16 cap 12#u16 (by simp; omega)
  obtain ⟨m8, hm8, w8⟩ := add16 c8 4#u16 (by rw [v8]; simp; omega)
  obtain ⟨m12, hm12, w12⟩ := add16 c12 4#u16 (by rw [v12]; simp; omega)
  unfold hardware.broker.irq.bind.msi_layout.layout
  cases is64 <;> cases pvm <;>
    simp only [h2, h4, h8, h12, hm8, hm12, bind_tc_ok, if_true, Bool.false_eq_true, if_false] <;>
    refine ⟨_, rfl, ?_⟩ <;> simp_all

#print axioms NonosExtraction.MsiRegLayout.layout_offsets

end NonosExtraction.MsiRegLayout
