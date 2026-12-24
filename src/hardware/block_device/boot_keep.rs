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

//! Keeping the disk the walk ended at (boot_loop.rs), with its verdict:
//! whether it carries the store the loader read. A boot disk whose store
//! starts otherwise is kept and failed for the boot, so nothing is written
//! to it and nothing else is kept. A head that could not be read keeps
//! nothing: the disk is asked again on the next pass.

use super::backend::Backend;
use super::boot_loop::Layout;
use super::booted::store_from_boot_disk;
use super::gpt::store_at;
use super::head_verdict::{head_verdict, Head, HEAD_SECTORS};
use super::kept::{keep, Verdict};
use super::read::read_on;
use super::store_copy::{head_copy, present, BASE_LBA};
use super::BlockDeviceError;

/// Keeps `l` and gives it back; DeviceFailure when it is failed for the
/// boot, or the error of the read when its head could not be read.
pub(super) fn decide(l: Layout) -> Result<Backend, BlockDeviceError> {
    let (b, places, tools) = l;
    let verdict = if store_from_boot_disk() {
        let copy = head_copy(HEAD_SECTORS).unwrap_or_default();
        let held = u64::try_from(copy.len().div_ceil(512)).unwrap_or(u64::MAX);
        if store_at(&places, BASE_LBA, held).is_none() {
            Verdict::Failed
        } else {
            let read = |sector: u64, out: &mut [u8]| {
                let n = u64::try_from(out.len().div_ceil(512)).unwrap_or(u64::MAX);
                let first = BASE_LBA.checked_add(sector).ok_or(BlockDeviceError::OutOfRange)?;
                let lba = store_at(&places, first, n).ok_or(BlockDeviceError::OutOfRange)?;
                read_on(b, lba, out)
            };
            match head_verdict(&copy, read) {
                Head::Agrees => Verdict::Agrees,
                Head::Differs => Verdict::Failed,
                Head::ReadFailed(e) => return Err(e),
            }
        }
    } else if present() {
        Verdict::Foreign
    } else {
        Verdict::Unchecked
    };
    match keep(b, places, tools, verdict) {
        (_, Verdict::Failed) => Err(BlockDeviceError::DeviceFailure),
        (kept, Verdict::Agrees | Verdict::Foreign | Verdict::Unchecked) => Ok(kept),
    }
}

/// The line the verdict of the disk kept gets, said by the pass that kept it.
pub(super) fn said(v: Verdict) -> Verdict {
    let line: &[u8] = match v {
        Verdict::Agrees => b"[STORE] the kept disk carries the store the loader read",
        Verdict::Foreign => {
            b"[STORE] the kept disk carries another store; the loader copy is set aside"
        }
        Verdict::Failed => {
            b"[BLOCK] the boot disk does not carry the store the loader read; failed for this \
              boot: reads from the loader copy only, writes refused"
        }
        Verdict::Unchecked => return v,
    };
    crate::sys::serial::println(line);
    v
}
