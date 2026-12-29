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
//! `nonos-matrix-usb-probe` only: the boot matrix reads one store sector from
//! the disk the block layer chose, which on its USB cells is the stick, since
//! a boot served from the loader's copy never asks the disk. Asked from the
//! init loop once a second until it says one line (probe_rule.rs); asking is
//! what makes the block layer pick the disk and say which, or say why a
//! stick it cannot address is passed over.

// The matrix boots the production desktop, so only a release is refused here;
// make image refuses the probe by name (tools/nonos_own_image).
#[cfg(feature = "nonos-release")]
compile_error!("nonos-matrix-usb-probe is a boot-matrix probe and never part of a release.");

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::probe_rule::{said, NO_COPY, PROBE_LBA};

/// The time of the first try plus one; zero before it.
static FIRST: AtomicU64 = AtomicU64::new(0);
static DONE: AtomicBool = AtomicBool::new(false);

pub fn tick(now_ms: u64) {
    if DONE.load(Ordering::Acquire) {
        return;
    }
    let _ =
        FIRST.compare_exchange(0, now_ms.saturating_add(1), Ordering::AcqRel, Ordering::Acquire);
    let waited = now_ms.saturating_sub(FIRST.load(Ordering::Acquire).saturating_sub(1));
    let (mut copy, mut disk) = ([0u8; 512], [0u8; 512]);
    let line = if !super::store_copy::read(PROBE_LBA, &mut copy) {
        Some(NO_COPY)
    } else {
        // Inside the scope of the own I/O of the kernel: init holds no disk right.
        let read = match super::volume_scope::probe_scope() {
            Some(_scope) => super::read_store(PROBE_LBA, &mut disk),
            None => Err(super::BlockDeviceError::NoCallerPid),
        };
        let caller = read.is_err_and(super::refusal::of_caller);
        said(read.is_ok(), copy == disk, caller, waited)
    };
    if let Some(line) = line {
        crate::sys::serial::println(line.as_bytes());
        DONE.store(true, Ordering::Release);
    }
}
