/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the market client reads the status of its capsule, on the extracted code of
`src/security/market_capsule/client/status_map.rs`.

The theorem: `lift` maps -22 to InvalidArgument, -5 to Malformed, -61 to NotFound, -129 to SignatureRefused, -116 to StaleSerial, -90 to OversizedRequest, and every other status to an unexpected status. No status
is read as success. It never fails.
-/

import NonosExtraction.ModSecurityMarketCapsuleClientStatusMap.Funs

open Aeneas Aeneas.Std Result
open nonos_m_security_market_capsule_client_status_map

set_option linter.hashCommand false

namespace NonosExtraction.MarketStatus

/-- The error each status is read as. -/
def errorOf (s : Int) : security.market_capsule.error.MarketError :=
  if s = -22 then .InvalidArgument
  else   if s = -5 then .Malformed
  else   if s = -61 then .NotFound
  else   if s = -129 then .SignatureRefused
  else   if s = -116 then .StaleSerial
  else   if s = -90 then .OversizedRequest
  else .UnexpectedStatus

/-- **Every status is read as an error, unknown ones as an unexpected status.** -/
theorem lift_is_the_map (status : Std.I32) :
    security.market_capsule.client.status_map.lift status = ok (errorOf status.val) := by
  unfold security.market_capsule.client.status_map.lift
  split
  · rfl
  · rfl
  · rfl
  · rfl
  · rfl
  · rfl
  · rename_i n0 n1 n2 n3 n4 n5
    have v0 : status.val ≠ -22 := fun e => n0 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v1 : status.val ≠ -5 := fun e => n1 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v2 : status.val ≠ -61 := fun e => n2 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v3 : status.val ≠ -129 := fun e => n3 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v4 : status.val ≠ -116 := fun e => n4 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v5 : status.val ≠ -90 := fun e => n5 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    simp [errorOf, v0, v1, v2, v3, v4, v5]

#print axioms NonosExtraction.MarketStatus.lift_is_the_map

end NonosExtraction.MarketStatus
