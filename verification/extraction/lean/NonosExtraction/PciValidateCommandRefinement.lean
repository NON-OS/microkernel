/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

What the write of a driver to the PCI Command register becomes, on the extracted
code of `src/hardware/broker/pci/command.rs`.

`validate_command` is the entry the broker routes every Command write
through: it reads the write, masked or plain, and hands the bits wanted to
`command_value`. The theorem: a write it turns into a Command action changes
only Memory Space, Bus Master and Interrupt Disable, sets Bus Master only for
a driver granted DMA and Memory Space only for one granted MMIO.
-/

import NonosExtraction.PciCommandValueRefinement

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_pci_command

set_option linter.hashCommand false

namespace NonosExtraction.PciValidateCommand

/-- **A Command write the broker lets through is within the driver grants.** -/
theorem validate_command_granted (new current : Std.U16) (masked : Bool) (may : Bool × Bool)
    (v : Std.U16)
    (h : hardware.broker.pci.command.validate_command new current masked may =
      ok (.Ok (.Command v))) :
    (v.val ^^^ current.val) &&& 0xFBF9 = 0 ∧
      (v.val &&& 4 ≠ 0 → may.1 = true) ∧ (v.val &&& 2 ≠ 0 → may.2 = true) := by
  obtain ⟨m1, m2⟩ := may
  unfold hardware.broker.pci.command.validate_command at h
  cases hd : (if masked then hardware.broker.pci.command_bits.exact new current
      else hardware.broker.pci.command_bits.plain new current) with
  | fail e => simp [hd] at h
  | div => simp [hd] at h
  | ok d =>
    cases d with
    | none =>
      simp [hd, core.option.Option.ok_or, core.result.Result.Insts.CoreOpsTry.branch,
        core.result.Result.Insts.CoreOpsTryTraitFromResidualResultInfallible.from_residual] at h
    | some val =>
      simp only [hd, bind_tc_ok, core.option.Option.ok_or,
        core.result.Result.Insts.CoreOpsTry.branch] at h
      cases hc : hardware.broker.pci.command_rule.command_value val current m1 m2 with
      | fail e => simp [hc] at h
      | div => simp [hc] at h
      | ok r =>
        cases r with
        | Ok value =>
          simp [hc] at h
          subst h
          exact NonosExtraction.PciCommandValue.accepted_is_granted val current m1 m2 value hc
        | Err e => cases e <;> simp [hc] at h

#print axioms NonosExtraction.PciValidateCommand.validate_command_granted

end NonosExtraction.PciValidateCommand
