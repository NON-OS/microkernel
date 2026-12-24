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

//! A run of bytes of a bundle from the kept disk (adr/0024). The driver
//! lands each step in a bounce buffer, and the bytes of the run are copied
//! from it into a buffer of the kernel that no driver reaches: no IOMMU
//! mapping, no lend. The caller checks that buffer and answers from it.
//! Shootdowns are served between steps.

use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use nonos_toolchain_bundle::{Placed, START_BOUNCE};

use super::read_rule::{keep, place, SECTOR, STEP};
use crate::hardware::block_device::{read_kept, tools};
use crate::syscall::microkernel::errnos::{ERRNO_IO, ERRNO_NOMEM};

const BOUNCE: usize = (STEP * SECTOR) as usize;

// The kernel build bounds a start by the bounce it names (start_span.rs).
const _: () = assert!(BOUNCE as u64 == START_BOUNCE);

/// Bytes `run` of the bundle `placed`, counted from its first byte. EIO
/// when no tools partition is kept, the run leaves it, or a read fails;
/// ENOMEM when the buffer cannot be had. Nothing is allocated before the
/// run is known to lie in the partition.
pub(super) fn fetch(placed: &Placed, run: &Range<u64>) -> Result<Vec<u8>, i64> {
    let extent = tools().ok_or(ERRNO_IO)?;
    let at = place(extent.first, extent.sectors, placed.start, run).ok_or(ERRNO_IO)?;
    let len = usize::try_from(run.end - run.start).map_err(|_| ERRNO_IO)?;
    let mut own = Vec::new();
    own.try_reserve_exact(len).map_err(|_| ERRNO_NOMEM)?;
    let mut bounce = vec![0u8; BOUNCE];
    let mut done = 0u64;
    while done < at.sectors {
        crate::smp::serve_shootdowns();
        let n = (at.sectors - done).min(STEP);
        let to_byte = |s: u64| s.checked_mul(SECTOR).and_then(|b| usize::try_from(b).ok());
        let (Some(from), Some(bytes)) = (to_byte(done), to_byte(n)) else {
            return Err(ERRNO_IO);
        };
        let step = bounce.get_mut(..bytes).ok_or(ERRNO_IO)?;
        read_kept(at.lba.checked_add(done).ok_or(ERRNO_IO)?, step).map_err(|_| ERRNO_IO)?;
        let got = from..from.checked_add(bytes).ok_or(ERRNO_IO)?;
        let mine = keep(at.skip, len, &got).ok_or(ERRNO_IO)?;
        own.extend_from_slice(step.get(mine).ok_or(ERRNO_IO)?);
        done += n;
    }
    if own.len() == len {
        Ok(own)
    } else {
        Err(ERRNO_IO)
    }
}
