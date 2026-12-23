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

//! The one line a boot gets when a pass gives up on a disk that keeps
//! refusing with no NONOS disk found before it: the pass returns the refusal
//! and keeps nothing, so no `[BLOCK] NONOS disk` line ever comes, and every
//! read past the loader copy waits on that disk in silence.

use alloc::format;
use core::sync::atomic::{AtomicBool, Ordering};

use super::backend::Backend;
use super::wait::{wait_over, BOOT_WAIT_MS};
use super::BlockDeviceError;

static TOLD: AtomicBool = AtomicBool::new(false);

/// Said once, and only once the wait for the boot disk has run out: before
/// that, a driver still starting is no cause for a line. A refusal of the
/// caller says nothing of the disk, so it spends nothing.
pub(super) fn gave_up(b: Backend, e: BlockDeviceError) {
    let caller = matches!(e, BlockDeviceError::AccessDenied | BlockDeviceError::NoCallerPid);
    if caller || !wait_over() || TOLD.swap(true, Ordering::Relaxed) {
        return;
    }
    let line = format!(
        "[BLOCK] {} still refused ({e:?}) {} s after the first refusal, with no NONOS disk \
         found before it; nothing kept, block I/O waits for it",
        b.shown(),
        BOOT_WAIT_MS / 1000
    );
    crate::sys::serial::println(line.as_bytes());
    crate::log::warn!("{}", line);
}
