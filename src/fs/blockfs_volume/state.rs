// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Volume state: `VolumeState` holds key and mount in the `VOLUME` trip lock,
//! whose `let_go` drops held sectors; `forget_holder` purges the rows of a pid and
//! `READS` is the read cache of the volume.

use crate::fs::blockfs::{BlockFsMount, ReadCache};
use crate::security::hardening::memory_sanitization::zero::secure_zero_slice;
use crate::services::lifecycle::TripLock;

pub(super) struct VolumeState {
    pub(super) key: [u8; 32],
    pub(super) mount: BlockFsMount,
}

/// A volume state let go, closed or replaced by the next one installed,
/// takes its key with it: the bytes it held are zeroed as it drops.
impl Drop for VolumeState {
    fn drop(&mut self) {
        secure_zero_slice(&mut self.key);
    }
}

/*
 * The open volume. A trip lock: its holder keeps it across the disk round
 * trips and may sleep or be killed there; a holder that never runs again is
 * swept by the next caller. Set or cleared only under the write hold, and
 * nothing keeps a reference into it across a give.
 */
pub(super) static VOLUME: TripLock<Option<VolumeState>> = TripLock::new(None, let_go);

/// A writer leaving, given or swept: what it held for the device is dropped
/// unsent. Runs under the rows or the write hold, so it must never wait.
fn let_go(_: &mut Option<VolumeState>, swept: bool) {
    crate::fs::cryptoblock::drop_held(swept);
}

/// A pid handed to a new process: every row the old one left in the
/// volume lock goes, the held sectors of a writer with it. Runs at purge.
pub(crate) fn forget_holder(pid: u32) {
    VOLUME.forget(pid);
}

/// The read cache of the volume. Its entries name the volume and the count of
/// writes made to it, so another volume, a moved window or any write leaves
/// nothing to reuse.
pub(super) static READS: ReadCache = ReadCache::new();

/// The key of the open volume zeroed, for the power-off and the panic, without
/// waiting. A holder keeps the lock while it sleeps for the disk, so on the
/// last CPU running the state is zeroed whoever is inside. While another CPU
/// may still run, only a free lock lets it: a writer whose key went to zero
/// under it would write sectors anyone can read. False when it was held.
pub(crate) fn wipe_key_now() -> bool {
    if crate::smp::last_cpu() {
        // SAFETY: `last_cpu` says every other CPU has halted and this one is
        // masked on its way to power-off, which never takes the volume again.
        unsafe { VOLUME.erase() };
        return true;
    }
    VOLUME.try_now(|v| v.iter_mut().for_each(|s| secure_zero_slice(&mut s.key))).is_some()
}
