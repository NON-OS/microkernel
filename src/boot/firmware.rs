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

//! The firmware blob handoff of the loader: `init` records the
//! `FirmwareHandoff` when it lists entries, and `get_firmware` finds an
//! entry by `FirmwareType`, with availability and count queries.

use crate::boot::handoff::types::{FirmwareEntry, FirmwareHandoff, FirmwareType};
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

static FIRMWARE_INITIALIZED: AtomicBool = AtomicBool::new(false);
static FIRMWARE_COUNT: AtomicUsize = AtomicUsize::new(0);
static FIRMWARE_PTR: AtomicU64 = AtomicU64::new(0);

pub fn init(handoff: &'static FirmwareHandoff) {
    if handoff.count > 0 {
        FIRMWARE_PTR.store(handoff as *const FirmwareHandoff as u64, Ordering::SeqCst);
        FIRMWARE_COUNT.store(handoff.count, Ordering::SeqCst);
        FIRMWARE_INITIALIZED.store(true, Ordering::SeqCst);
    }
}

pub fn is_available() -> bool {
    FIRMWARE_INITIALIZED.load(Ordering::Relaxed)
}

pub fn count() -> usize {
    FIRMWARE_COUNT.load(Ordering::Relaxed)
}

fn get_handoff() -> Option<&'static FirmwareHandoff> {
    if !is_available() {
        return None;
    }
    let ptr = FIRMWARE_PTR.load(Ordering::Acquire);
    if ptr == 0 {
        return None;
    }
    // SAFETY: FIRMWARE_PTR is non-zero only once the boot path stored the
    // address of the FirmwareHandoff of the loader, which stays mapped and
    // unchanged for the life of the kernel; only shared references are formed.
    unsafe { Some(&*(ptr as *const FirmwareHandoff)) }
}

pub fn get_firmware(fw_type: FirmwareType) -> Option<&'static FirmwareEntry> {
    let handoff = get_handoff()?;
    handoff.get_firmware(fw_type)
}
