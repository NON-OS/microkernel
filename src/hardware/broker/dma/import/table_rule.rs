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

//! The live imports, pure: who holds which, and which a drain takes.
//! kernel_proofs::surface_import.

extern crate alloc;

use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Import {
    pub id: u64,
    /// The holder (thread group) of the device, in whose domain the
    /// frames sit.
    pub pid: u32,
    /// The holder that keeps the surface attached: the importer of a
    /// scanout, the same as `pid`; the reader of a block lend, which the
    /// kernel lends to the driver of the drive for one call.
    pub lender: u32,
    /// The device writes the frames (a block lend) rather than reads them.
    pub device_writes: bool,
    pub device_id: u64,
    pub epoch: u64,
    pub handle: u64,
    pub iova: u64,
    pub length: u64,
    /// The frames of the surface, as runs, for the quarantine.
    pub runs: Vec<(u64, u64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnimportError {
    Unknown,
    NotHolder,
}

/// The scanout imports `pid` holds: a block lend in flight takes no slot
/// of those of a display.
pub(crate) fn held_by(list: &[Import], pid: u32) -> usize {
    // An indexed loop; the iterator form is outside the fragment the
    // extraction translates.
    let mut n = 0;
    let mut i = 0;
    while i < list.len() {
        if list[i].pid == pid && !list[i].device_writes {
            n += 1;
        }
        i += 1;
    }
    n
}

/// Taken out when `pid` lets its attach of `handle` go: every import of
/// the frames it lent, whichever device holds them.
pub(crate) fn for_attach(i: &Import, pid: u32, handle: u64) -> bool {
    i.lender == pid && i.handle == handle
}

/// Taken out when `pid` releases or loses `device_id`.
pub(crate) fn for_device(i: &Import, pid: u32, device_id: u64) -> bool {
    i.pid == pid && i.device_id == device_id
}

/// Taken out when `pid` exits: what it holds and what it lent.
pub(crate) fn for_pid(i: &Import, pid: u32) -> bool {
    i.pid == pid || i.lender == pid
}

/// The import of the holder `id`, out of the list.
pub(crate) fn take_one(list: &mut Vec<Import>, pid: u32, id: u64) -> Result<Import, UnimportError> {
    let at = list.iter().position(|i| i.id == id).ok_or(UnimportError::Unknown)?;
    if list[at].pid != pid {
        return Err(UnimportError::NotHolder);
    }
    Ok(list.remove(at))
}

/// Every import `pick` names, out of the list, oldest first.
pub(crate) fn take_where(list: &mut Vec<Import>, pick: impl Fn(&Import) -> bool) -> Vec<Import> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < list.len() {
        if pick(&list[i]) {
            out.push(list.remove(i));
        } else {
            i += 1;
        }
    }
    out
}

/// Whether a drain gives the IOVA of the import run back. A scanout goes back.
/// A block lend is drained while its read may still be in flight (the
/// reader lets the surface go, or exits, while the drive works), so its run
/// is held as `hold_back` holds one, until the domain of the driver goes: a late
/// write then faults and never lands in the frames of a later lend.
pub(crate) fn drain_gives_run_back(i: &Import) -> bool {
    !i.device_writes
}
