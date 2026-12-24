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

//! The disk kept for this boot, and where its store and plan lie: chosen
//! once, then answered without asking any disk again.

use core::sync::atomic::{AtomicBool, Ordering};

use spin::Once;

use super::announce::announce;
use super::backend::Backend;
use super::boot_keep::said;
use super::gpt::{Extent, Places};
use super::BlockDeviceError;

/// What the kept disk carries against the loader copy of the store
/// (boot_keep.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// The store the loader read.
    Agrees,
    /// The boot disk, with another store: failed for the boot.
    Failed,
    /// Not the disk the loader read the copy from: the copy is set aside.
    Foreign,
    /// No copy to compare.
    Unchecked,
}

static SELECTED: Once<(Backend, Places, Option<Extent>, Verdict)> = Once::new();
static TOLD_NONE: AtomicBool = AtomicBool::new(false);

/// The disk already kept for this boot, without asking any disk.
pub fn chosen() -> Option<Backend> {
    SELECTED.get().map(|k| k.0)
}

/// Where the kept disk's store and plan lie.
pub fn places() -> Option<Places> {
    SELECTED.get().map(|k| k.1)
}

/// The tools partition of the kept disk, when its table names one.
pub fn tools() -> Option<Extent> {
    SELECTED.get().and_then(|k| k.2)
}

/// Keeps `b` with verdict `v`, unless a disk is kept already; gives back
/// the kept disk and its verdict, so a pass that lost keeps nothing of its
/// own.
pub(super) fn keep(b: Backend, p: Places, t: Option<Extent>, v: Verdict) -> (Backend, Verdict) {
    let k = SELECTED.call_once(|| (announce(b, &p, t), p, t, said(v)));
    (k.0, k.3)
}

/// The verdict of the kept disk.
pub(super) fn verdict() -> Option<Verdict> {
    SELECTED.get().map(|k| k.3)
}

/// The kept disk for any read or write of it: DeviceFailure once it is
/// failed for the boot.
pub(super) fn usable() -> Result<Option<Backend>, BlockDeviceError> {
    match SELECTED.get() {
        Some(k) if k.3 == Verdict::Failed => Err(BlockDeviceError::DeviceFailure),
        k => Ok(k.map(|k| k.0)),
    }
}

pub(super) fn none() -> BlockDeviceError {
    if !TOLD_NONE.swap(true, Ordering::Relaxed) {
        let line = "[BLOCK] no disk carries the NONOS store or disk plan yet; block I/O refused";
        crate::sys::serial::println(line.as_bytes());
        crate::log::warn!("{}", line);
    }
    BlockDeviceError::Dead
}
