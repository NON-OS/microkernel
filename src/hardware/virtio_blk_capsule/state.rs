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

//! Liveness state for each virtio-blk driver instance, and how many were
//! started, so the block layer asks only those (block_device::order).

use core::sync::atomic::{AtomicUsize, Ordering};

use super::instances::MAX;
use crate::services::lifecycle::CapsuleState;

static STATES: [CapsuleState; MAX] =
    [CapsuleState::new(), CapsuleState::new(), CapsuleState::new(), CapsuleState::new()];
static STARTED: AtomicUsize = AtomicUsize::new(0);

pub(super) fn set_alive(n: usize, pid: u32) {
    if let Some(s) = STATES.get(n) {
        s.set_alive(pid);
        STARTED.fetch_max(n + 1, Ordering::AcqRel);
    }
}

/// The state of instance `n`, None past the last declared.
pub(super) fn state(n: usize) -> Option<&'static CapsuleState> {
    STATES.get(n)
}

/// The state of each instance, as the boot plan and the supervisor hold it.
pub const STATE_FNS: [fn() -> &'static CapsuleState; MAX] =
    [|| &STATES[0], || &STATES[1], || &STATES[2], || &STATES[3]];

/// The state of the first instance.
pub fn shared_state() -> &'static CapsuleState {
    &STATES[0]
}

/// How many instances have been started: the virtio-blk keys of the block layer
/// run from 0 below it.
pub fn started() -> usize {
    STARTED.load(Ordering::Acquire)
}
