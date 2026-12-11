/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

When a display claim may be made ready, on the extracted code of
`src/hardware/broker/claim/scanout_rule.rs`.

The boot framebuffer is handed to one display capsule at a time. Once the
console has let it go, bootfb is never claimed again this boot; and a claim on
a device whose BAR covers the framebuffer waits while the claim of the bootfb is ready
or leaving, so two owners never scan out the same pixels. The theorems:
`at_admit` refuses a bootfb claim after surrender, holds back a covering claim
exactly while the claim of the bootfb is Ready or Leaving, and admits everything else.
-/

import NonosExtraction.ModHardwareBrokerClaimScanoutRule.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_broker_claim_scanout_rule

set_option linter.hashCommand false

namespace NonosExtraction.ScanoutAdmit

open hardware.broker.claim.types

/-the claim of - Bootfb is ready or on its way out. -/
def busy : Option Stage → Bool
  | some .Ready => true
  | some .Leaving => true
  | _ => false

/-- **The scanout admission rule.** -/
theorem at_admit_is (is_fb surrendered covers : Bool) (fb : Option Stage) :
    hardware.broker.claim.scanout_rule.at_admit is_fb surrendered covers fb =
      ok (if is_fb && surrendered then .Err .Refused
        else if covers && busy fb then .Err .Resetting else .Ok ()) := by
  unfold hardware.broker.claim.scanout_rule.at_admit
  rcases fb with _ | ⟨_ | _ | _ | _ | _⟩ <;> cases is_fb <;> cases surrendered <;>
    cases covers <;> rfl

#print axioms NonosExtraction.ScanoutAdmit.at_admit_is

end NonosExtraction.ScanoutAdmit
