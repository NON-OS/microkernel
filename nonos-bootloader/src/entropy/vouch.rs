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

//! Whether the seed handed to the kernel holds EFI_RNG_PROTOCOL output. Each
//! collection says whether the generator of the firmware answered; the one that
//! made the seed of the kernel is kept, and becomes the handoff RNG_FIRMWARE
//! bit. The kernel counts that seed toward its own only with the bit set.

use core::sync::atomic::{AtomicBool, Ordering};

static LAST: AtomicBool = AtomicBool::new(false);
static SEED: AtomicBool = AtomicBool::new(false);

pub(super) fn answered(firmware: bool) {
    LAST.store(firmware, Ordering::SeqCst);
}

/// Called right after the collection that made the seed of the kernel.
pub fn keep_for_seed() {
    SEED.store(LAST.load(Ordering::SeqCst), Ordering::SeqCst);
}

pub fn seed_from_firmware() -> bool {
    SEED.load(Ordering::SeqCst)
}
