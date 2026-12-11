/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The SPEC_CTRL bits every CPU carries, on the extracted code of
`src/security/hardening/spectre_mitigations/policy.rs`.

`cpu_apply::decide` computes the word once from what CPUID reports, and each
CPU ORs it into IA32_SPEC_CTRL. The theorem says the word is IBRS (bit 0)
exactly when the part offers IBRS, STIBP (bit 1) exactly when it offers
STIBP, and SSBD (bit 2) exactly when it offers SSBD, and nothing else: every
control the part has is turned on, and no bit the part did not report is
written into the MSR. It never fails. The CPUID read and the MSR write are
outside this function.
-/

import NonosExtraction.ModSecurityHardeningSpectreMitigationsCpuApply.Funs

open Aeneas Aeneas.Std Result
open nonos_m_security_hardening_spectre_mitigations_cpu_apply

set_option linter.hashCommand false

namespace NonosExtraction.SpecCtrlBits

theorem spec_ctrl_bits_is_what_the_part_offers (ibrs stibp ssbd : Bool) :
    security.hardening.spectre_mitigations.policy.spec_ctrl_bits ibrs stibp ssbd =
      ok ⟨BitVec.ofNat 64 ((if ibrs then 1 else 0) + (if stibp then 2 else 0) +
        (if ssbd then 4 else 0))⟩ := by
  cases ibrs <;> cases stibp <;> cases ssbd <;>
    simp only [security.hardening.spectre_mitigations.policy.spec_ctrl_bits,
      security.hardening.spectre_mitigations.constants.SPEC_CTRL_IBRS,
      security.hardening.spectre_mitigations.constants.SPEC_CTRL_STIBP,
      security.hardening.spectre_mitigations.constants.SPEC_CTRL_SSBD,
      Bool.false_eq_true, ite_false, ite_true, bind_tc_ok] <;> rfl

#print axioms NonosExtraction.SpecCtrlBits.spec_ctrl_bits_is_what_the_part_offers

end NonosExtraction.SpecCtrlBits
