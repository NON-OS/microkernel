/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

How the virtio-blk client reads the status of its capsule, on the extracted code of
`src/hardware/virtio_blk_capsule/client/status_map.rs`.

The theorem: `lift` maps -22 to an invalid argument, -6 to out of range, -90 to
an oversized request, and every other status, -5 and any code the capsule
should not send, to a device failure. No status is read as success. It never
fails.
-/

import NonosExtraction.ModHardwareVirtioBlkCapsuleClientStatusMap.Funs

open Aeneas Aeneas.Std Result
open nonos_m_hardware_virtio_blk_capsule_client_status_map

set_option linter.hashCommand false

namespace NonosExtraction.VirtioBlkStatus

/-- The error each status is read as. -/
def errorOf (s : Int) : hardware.virtio_blk_capsule.error.DriverBlkError :=
  if s = -22 then .InvalidArgument
  else if s = -6 then .OutOfRange
  else if s = -90 then .OversizedRequest
  else .DeviceFailure

/-- **Every status is read as one of the four errors.** -/
theorem lift_is_the_map (status : Std.I32) :
    hardware.virtio_blk_capsule.client.status_map.lift status = ok (errorOf status.val) := by
  unfold hardware.virtio_blk_capsule.client.status_map.lift
  split
  · rfl
  · rfl
  · rfl
  · rfl
  · rename_i n1 n2 n3 n4
    have v1 : status.val ≠ -22 := fun e => n1 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v3 : status.val ≠ -6 := fun e => n3 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    have v4 : status.val ≠ -90 := fun e => n4 (IScalar.eq_of_val_eq (by rw [e]; rfl))
    simp [errorOf, v1, v3, v4]

#print axioms NonosExtraction.VirtioBlkStatus.lift_is_the_map

end NonosExtraction.VirtioBlkStatus
