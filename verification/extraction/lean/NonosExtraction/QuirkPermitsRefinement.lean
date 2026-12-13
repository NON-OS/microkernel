/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

**What a quirk write the broker lets through can change**, on the
extracted `permits` of `src/hardware/broker/pci/quirk_bits/writable.rs`.
`permits_bits`: when `permits` answers `some true`, the register has a
mask (`writable`), every bit outside the mask keeps its current value,
and no bit the register lets a driver only clear (`clear_only`) goes from
clear to set. `permits_closed`: a register with no mask answers `none`,
so the write is refused.
-/

import NonosExtraction.QuirkWritableRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_pci_quirk_bits_writable

set_option linter.hashCommand false

namespace NonosExtraction.QuirkWritable

theorem permits_bits (id : hardware.broker.pci.quirk_bits.ident.Ident) (offset : Std.U32)
    (new current : Std.U16)
    (h : hardware.broker.pci.quirk_bits.writable.permits id offset new current = ok (some true)) :
    ∃ mask, hardware.broker.pci.quirk_bits.writable.writable id offset = ok (some mask) ∧
      (∀ i < 16, mask.val.testBit i = false → new.val.testBit i = current.val.testBit i) ∧
      ∃ c, hardware.broker.pci.quirk_bits.writable.clear_only id offset = ok c ∧
        ∀ i < 16, c.val.testBit i = true → current.val.testBit i = false →
          new.val.testBit i = false := by
  unfold hardware.broker.pci.quirk_bits.writable.permits at h
  rcases hw : hardware.broker.pci.quirk_bits.writable.writable id offset with (_ | mask) | e | _ <;>
    simp [hw, core.option.Option.Insts.CoreOpsTry_traitTry.branch,
      core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual] at h
  rcases ho : hardware.broker.pci.quirk_bits.writable.only mask new current with b | e | _ <;>
    simp only [ho, bind_tc_ok, bind_tc_fail, bind_tc_div, reduceCtorEq] at h
  cases b with
  | false => simp at h
  | true =>
    rcases hc : hardware.broker.pci.quirk_bits.writable.clear_only id offset with c | e | _ <;>
      simp [hc, lift] at h
    refine ⟨mask, rfl, (only_keeps_the_rest mask new current).mp ho, c, rfl, fun i hi hci hcur => ?_⟩
    have := congrArg (fun x : Std.U16 => x.val.testBit i) h
    simp only [UScalar.val_and, Nat.testBit_and, Bits.testBit_val_not, hci, hcur] at this
    simpa [UScalarTy.numBits, hi] using this

theorem permits_closed (id : hardware.broker.pci.quirk_bits.ident.Ident) (offset : Std.U32)
    (new current : Std.U16)
    (h : hardware.broker.pci.quirk_bits.writable.writable id offset = ok none) :
    hardware.broker.pci.quirk_bits.writable.permits id offset new current = ok none := by
  unfold hardware.broker.pci.quirk_bits.writable.permits
  simp [h, core.option.Option.Insts.CoreOpsTry_traitTry.branch,
    core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionInfallible.from_residual]

#print axioms permits_bits
#print axioms permits_closed

end NonosExtraction.QuirkWritable
