/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the NVMe client reads the status of its capsule, on the extracted code of
`src/hardware/nvme_capsule/client/status_map.rs`.

The theorem: `lift` maps -22 to InvalidArgument, -5 to DeviceFailure, -6 to OutOfRange, -19 to Unsupported, -90 to OversizedRequest, and every other status to a device failure. No status
is read as success. It never fails.
-/

import NonosExtraction.ModHardwareNvmeCapsuleClientStatusMap.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_nvme_capsule_client_status_map

set_option linter.hashCommand false

namespace NonosExtraction.NvmeStatus

/-- The error each status is read as. -/
def errorOf (s : Int) : hardware.nvme_capsule.error.DriverNvmeError :=
  if s = -22 then .InvalidArgument
  else   if s = -5 then .DeviceFailure
  else   if s = -6 then .OutOfRange
  else   if s = -19 then .Unsupported
  else   if s = -90 then .OversizedRequest
  else .DeviceFailure

/-- **Every status is read as an error, unknown ones as a device failure.** -/
theorem lift_is_the_map (status : Std.I32) :
    hardware.nvme_capsule.client.status_map.lift status = ok (errorOf status.val) := by
  unfold hardware.nvme_capsule.client.status_map.lift
  split
  · rfl
  · rfl
  · rfl
  · rfl
  · rfl
  · rename_i n0 n1 n2 n3 n4
    have v0 : status.val ≠ -22 := fun e => n0 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v1 : status.val ≠ -5 := fun e => n1 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v2 : status.val ≠ -6 := fun e => n2 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v3 : status.val ≠ -19 := fun e => n3 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v4 : status.val ≠ -90 := fun e => n4 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    simp [errorOf, v0, v1, v2, v3, v4]

#print axioms NonosExtraction.NvmeStatus.lift_is_the_map

end NonosExtraction.NvmeStatus
