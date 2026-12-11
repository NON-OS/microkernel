/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What a driver may write to the PCI Command register of a device, on the extracted
code of `src/hardware/broker/pci/command_rule.rs`.

The broker stores the Command of a driver write only through `command_value`.
Bus Master lets the device start DMA and Memory Space lets it decode its
memory BARs, so each is gated on the driver holding the matching capability.
The theorems: a value `command_value` accepts differs from the current
register only in Memory Space, Bus Master and Interrupt Disable; it has Bus
Master set only for a caller that may master the bus; and it has Memory Space
set only for a caller that may map MMIO. Whatever a driver writes, the device
never gains DMA or memory decoding the driver was not granted.
-/

import NonosExtraction.ModHardwareBrokerPciCommand.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_pci_command

set_option linter.hashCommand false

namespace NonosExtraction.PciCommandValue

open hardware.broker.pci.command_rule

private theorem bind_ok {α β : Type} {m : Result α} {k : α → Result β} {v : β}
    (h : (m >>= k) = ok v) : ∃ a, m = ok a ∧ k a = ok v := by
  cases m with
  | ok a => exact ⟨a, rfl, h⟩
  | fail e => cases h
  | div => cases h

private theorem bm : BUS_MASTER = ok 4#u16 := by unfold BUS_MASTER; rfl
private theorem ms : MEMORY_SPACE = ok 2#u16 := by unfold MEMORY_SPACE; rfl
private theorem wr : WRITABLE = ok 1030#u16 := by
  unfold WRITABLE INTERRUPT_DISABLE; simp only [bm, ms, bind_tc_ok]; rfl

/-- **An accepted Command value changes only the writable bits, and sets Bus
    Master and Memory Space only for a caller granted them.** -/
theorem accepted_is_granted (new current : Std.U16) (may_master may_mmio : Bool) (v : Std.U16)
    (h : hardware.broker.pci.command_rule.command_value new current may_master may_mmio = ok (.Ok v)) :
    (v.val ^^^ current.val) &&& 0xFBF9 = 0 ∧
      (v.val &&& 4 ≠ 0 → may_master = true) ∧
      (v.val &&& 2 ≠ 0 → may_mmio = true) := by
  have hm : ((64505#16#uscalar : Std.U16)).val = 0xFBF9 := rfl
  unfold hardware.broker.pci.command_rule.command_value at h
  simp only [wr, lift, bind_tc_ok] at h
  obtain ⟨d, hd, h⟩ := bind_ok h
  simp only [bm, ms, bind_tc_ok] at h
  split_ifs at h with h1 h2 h3 h4 h5 h6 h7 <;>
    simp only [ok.injEq, reduceCtorEq, core.result.Result.Ok.injEq] at h <;> subst h <;>
    simp_all

#print axioms NonosExtraction.PciCommandValue.accepted_is_granted

end NonosExtraction.PciCommandValue
