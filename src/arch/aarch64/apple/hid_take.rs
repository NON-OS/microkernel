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

//! The reading end of the HID relay of MTP, for MkAppleHidRead
//! (src/syscall/microkernel/apple_hid_read.rs). The record is copied out
//! under the lock and handed back with the lock released, so user memory is
//! never touched while the relay is held.

extern crate alloc;
use alloc::vec::Vec;

use super::hid_relay::TakeError;
use super::mtp::{step, RELAY};
use crate::services::registry::lookup_service;
use crate::syscall::microkernel::apple_hid_read::OWNER;
use crate::syscall::microkernel::errnos::{
    ERRNO_AGAIN, ERRNO_NODEV, ERRNO_NOMEM, ERRNO_PERM, ERRNO_RANGE,
};

/// Whether MTP is up and its relay open.
pub fn open() -> bool {
    RELAY.lock().is_some()
}

/// The oldest record for the process serving `OWNER`, the one caller the
/// handler lets through, when it fits `room`, or the errno of the call; a
/// record that does not come out stays. What MTP sent since is taken in
/// first, so a key waits for this read and not for the next step of init.
pub fn take(room: usize) -> Result<Vec<u8>, i64> {
    step();
    let reader = lookup_service(OWNER).map(|endpoint| endpoint.pid);
    let mut relay = RELAY.lock();
    let relay = relay.as_mut().ok_or(ERRNO_NODEV)?;
    relay.read_by(reader.ok_or(ERRNO_PERM)?);
    relay.take(room).map_err(|e| match e {
        TakeError::Empty => ERRNO_AGAIN,
        TakeError::TooSmall => ERRNO_RANGE,
        TakeError::NoMemory => ERRNO_NOMEM,
    })
}
