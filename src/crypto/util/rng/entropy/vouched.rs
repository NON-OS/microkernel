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

//! Seed bytes a device vouched for: the EFI_RNG_PROTOCOL output of the firmware,
//! when the loader handed it over with RNG_FIRMWARE set, and those of TPM2_GetRandom.
//! Each is held once and counted once: the first seed that takes them gets
//! them, and they are wiped as they are taken. What was vouched this boot is
//! kept for the boot report and its rule.

use core::sync::atomic::{AtomicBool, Ordering};

use spin::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Firmware,
    Tpm,
}

pub(super) const ROOM: usize = 64;

struct Held {
    bytes: [u8; ROOM],
    len: usize,
}

static HELD: Mutex<Held> = Mutex::new(Held { bytes: [0; ROOM], len: 0 });
static FIRMWARE: AtomicBool = AtomicBool::new(false);
static TPM: AtomicBool = AtomicBool::new(false);

fn flag(d: Device) -> &'static AtomicBool {
    match d {
        Device::Firmware => &FIRMWARE,
        Device::Tpm => &TPM,
    }
}

/// Hold `seed` for the next seed made. A third batch before any is taken
/// finds no room and is not held, so it is not marked vouched either.
pub fn vouch(d: Device, seed: &[u8; 32]) {
    let mut h = HELD.lock();
    let at = h.len;
    let Some(slot) = h.bytes.get_mut(at..at + seed.len()) else { return };
    slot.copy_from_slice(seed);
    h.len += seed.len();
    flag(d).store(true, Ordering::SeqCst);
}

/// Whether `d` vouched for bytes this boot.
pub fn vouched(d: Device) -> bool {
    flag(d).load(Ordering::SeqCst)
}

/// The held bytes and how many there are, once; None when none are held.
pub(super) fn take() -> Option<([u8; ROOM], usize)> {
    let mut h = HELD.lock();
    if h.len == 0 {
        return None;
    }
    let out = (h.bytes, h.len);
    for b in h.bytes.iter_mut() {
        // SAFETY: `b` is a live, exclusively borrowed byte of the held buffer.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
    h.len = 0;
    Some(out)
}
