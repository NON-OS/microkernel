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

//! Step 9 of a staged load (ADR 0004, checks page): the image copied from
//! user memory into its run one `SERVE_UNIT` at a time, each unit hashed as
//! it now lies in the run, shootdowns served and the CPU yielded after each.
//! The caller may rewrite its buffer meanwhile: the digest and the loader
//! read only the run. A thread killed at a yield leaves the run in its entry.

use crate::security::capsule_attest::Staging;
use crate::smp::SERVE_UNIT;
use crate::syscall::microkernel::errnos::ERRNO_FAULT;

/// Copy the image at user `ptr` into `image`, a unit at a time; the digest
/// of every byte as it lay in the run, or EFAULT.
pub(super) fn stage(image: &mut [u8], ptr: u64) -> Result<Staging, i64> {
    if crate::usercopy::validate_user_read(ptr, image.len()).is_err() {
        return Err(ERRNO_FAULT);
    }
    let mut staging = Staging::default();
    for at in (0..image.len()).step_by(SERVE_UNIT) {
        let to = at.saturating_add(SERVE_UNIT).min(image.len());
        let unit = image.get_mut(at..to).ok_or(ERRNO_FAULT)?;
        let from =
            ptr.checked_add(u64::try_from(at).map_err(|_| ERRNO_FAULT)?).ok_or(ERRNO_FAULT)?;
        crate::usercopy::copy_from_user(from, unit).map_err(|_| ERRNO_FAULT)?;
        if !staging.hash_to(image, to) {
            return Err(ERRNO_FAULT);
        }
        crate::smp::serve_shootdowns();
        crate::sched::yield_now();
    }
    Ok(staging)
}
