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
//! A block lend (docs/kernel/tide-direct-read.md): the kernel puts a
//! surface the reader holds attached into the domain of the driver of the drive,
//! write only, at one IOVA run, for one read, and takes it out before the
//! the call returns of read. The record is that of a scanout import, with the driver as
//! the device holder and the reader as the lender, so every drain that
//! takes an import out takes a lend out too: the reader letting the surface
//! go or exiting, the drive released, the driver gone.

use super::lend_rule::{admit, admit_held, admit_surface, lent_pages, unmade};
use super::lend_rule::{LendRefusal, Unmade};
use super::lend_rule::{DEVICE_READS, DEVICE_WRITES};
use super::records::{allocate_id, RECORDS};
use super::runs::{runs, PAGE};
use super::table_rule::{take_one, Import};
use crate::hardware::broker::claim;
use crate::hardware::broker::confine::{held_bytes, map_import, NoAddress};
use crate::kernel_core::surface_registry::pin::import_view::with_attached;
use crate::kernel_core::surface_registry::share::may_write;

/// Where the drive may write the lent surface, and the lend to give back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Lent {
    pub(crate) iova: u64,
    pub(crate) length: u64,
    pub(crate) id: u64,
}

/// Lend the first `pages` pages of `lender` surface `handle`, the pages a
/// planned read writes, to the one drive `driver` holds.
pub(crate) fn lend_surface(
    lender: u32,
    handle: u64,
    driver: u32,
    pages: usize,
) -> Result<Lent, LendRefusal> {
    // Held until the lend is recorded: a release of the drive waits it
    // out, then drains what it finds.
    let held = claim::lookup_held(driver);
    let iommu = crate::memory::iommu::capabilities().enforcing;
    admit(held.is_some(), iommu)?;
    let in_domain = held_bytes(driver).saturating_add(super::fence::parked_bytes(driver));
    let runs_held = usize::try_from(in_domain / PAGE).unwrap_or(usize::MAX);
    admit_held(runs_held, pages)?;
    let (device_id, epoch) = held.as_ref().map_or((0, 0), |c| (c.device_id, c.epoch));
    let lent = with_attached(lender, handle, |attached, frames| {
        // Under the gate, as attach_surface asks it: no share is taken back
        // between this answer and the record of the lend.
        let writable = may_write(handle, lender);
        admit_surface(attached, writable, frames.len(), pages)?;
        let frames = &frames[..lent_pages(frames.len(), pages)];
        let runs = runs(frames.iter().map(|f| f.as_u64()));
        let length = (frames.len() as u64).saturating_mul(PAGE);
        let access = (DEVICE_READS, DEVICE_WRITES);
        let iova = map_import(driver, device_id, &runs, length, access).map_err(|e| {
            let (refusal, reachable) = unmade(match e {
                NoAddress::Unconfined => Unmade::Unconfined,
                NoAddress::Failed => Unmade::Failed,
                NoAddress::Stranded => Unmade::Stranded,
            });
            if reachable {
                super::drop::quarantine(&runs);
            }
            refusal
        })?;
        let id = allocate_id();
        let (pid, device_writes) = (driver, DEVICE_WRITES);
        let record =
            Import { id, pid, lender, device_writes, device_id, epoch, handle, iova, length, runs };
        RECORDS.lock().push(record);
        Ok(Lent { iova, length, id })
    });
    drop(held);
    lent
}

/// The lend `id` out of the domain of the driver, the IOTLB invalidation waited
/// on. A drain that ended either side first has taken it out already, and
/// there is nothing left to give back.
pub(crate) fn give_back(driver: u32, id: u64) {
    if let Ok(gone) = take_one(&mut RECORDS.lock(), driver, id) {
        super::drop::take_out_answered(&gone);
    }
}

/// The lend `id` out of the domain of the driver after a read the driver did not
/// answer: parked (`out_rule`), its frames out of the allocator for good and
/// its map left until the driver answers a later request, so a write still
/// in the queue lands of the drive where it was aimed and on no later lend.
pub(crate) fn hold_back(driver: u32, id: u64) {
    if let Ok(gone) = take_one(&mut RECORDS.lock(), driver, id) {
        super::drop::take_out(&gone);
    }
}
