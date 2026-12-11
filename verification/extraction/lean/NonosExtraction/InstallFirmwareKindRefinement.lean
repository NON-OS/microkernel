/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

Which install sources are device firmware, on the extracted code of
`src/syscall/microkernel/install_source_kinds.rs`.

The installer names each source by a kind number; the eight kinds from 0x20 are
the device firmware files, which are written to their own place. The theorem:
`is_firmware` is true exactly for the kinds 0x20 to 0x27. `Range::contains` is
the definition in `NonosExtraction.Std.External`. It never fails.
-/

import NonosExtraction.ModSyscallMicrokernelInstallSourceKinds.Funs

open Aeneas Aeneas.Std Result
open nonos_m_syscall_microkernel_install_source_kinds

set_option linter.hashCommand false

namespace NonosExtraction.InstallFirmwareKind

/-- **Firmware kinds are exactly 0x20 to 0x27.** -/
theorem is_firmware_is_the_range (kind : Std.U64) :
    syscall.microkernel.install_source_kinds.is_firmware kind =
      ok (decide (32 ≤ kind.val ∧ kind.val < 40)) := by
  have hf : syscall.microkernel.install_source_kinds.KIND_FIRMWARE_FIRST.val = 32 := by
    unfold syscall.microkernel.install_source_kinds.KIND_FIRMWARE_FIRST; rfl
  have hn : syscall.microkernel.install_source_kinds.FIRMWARE_FILES.val = 8 := by
    unfold syscall.microkernel.install_source_kinds.FIRMWARE_FILES; rfl
  obtain ⟨e, he, hev⟩ := WP.spec_imp_exists
    (UScalar.add_spec (x := syscall.microkernel.install_source_kinds.KIND_FIRMWARE_FIRST)
      (y := syscall.microkernel.install_source_kinds.FIRMWARE_FILES)
      (by rw [hf, hn, UScalar.max_UScalarTy_U32_eq, U32.max_eq]; decide))
  rw [hf, hn] at hev
  unfold syscall.microkernel.install_source_kinds.is_firmware
  simp only [he, lift, bind_tc_ok, core.ops.range.Range.contains, liftFun2,
    core.cmp.impls.PartialOrdU64.le, core.cmp.impls.PartialOrdU64.lt,
    core.convert.num.FromU64U32.from_val_eq, hf, hev]
  by_cases h1 : 32 ≤ kind.val <;> simp [h1]

#print axioms NonosExtraction.InstallFirmwareKind.is_firmware_is_the_range

end NonosExtraction.InstallFirmwareKind
