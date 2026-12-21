// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The capsule verify attestation gate: `check` requires a non-empty trailer
//! that passes `verify_measured` against the image and the required caps of
//! the manifest, recording the measurement; else `EACCES`.

use crate::process::foreign::seal::kind::PUBLISHER;
use crate::security::capsule_attest::{verify_measured, MeasuredImage};
use crate::security::capsule_manifest::CapsuleManifest;
use crate::syscall::microkernel::errnos::ERRNO_ACCES;

pub(super) fn check(
    manifest: &CapsuleManifest,
    image: &MeasuredImage<'_>,
    trailer: &[u8],
) -> Result<(), i64> {
    /* Every tier needs a trailer that verifies, as the spawn gate does. */
    if trailer.is_empty() {
        return Err(ERRNO_ACCES);
    }
    // This path answers "would this verify". The registry is filled from the
    // spawn path, which has a pid; the family of a supervisor keeps the measurement.
    match verify_measured(trailer, image, manifest.required_caps) {
        Ok(p) => {
            crate::process::foreign::seal::measured(p.measurement(), PUBLISHER);
            Ok(())
        }
        Err(_) => Err(ERRNO_ACCES),
    }
}
