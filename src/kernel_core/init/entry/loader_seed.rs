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

//! The seed an aarch64 NONOS loader hands over in its handoff record. The
//! Apple first stage takes it from the random-seed iBoot leaves (the SEP
//! TRNG) and sets RNG_FIRMWARE; the M5 has no RNDR, so it is the seed the
//! kernel can count there. As the x86_64 entry does with the UEFI loader
//! (entry/security.rs): always mixed in, counted toward a seed (vouched as
//! the firmware) only with RNG_FIRMWARE, then wiped from the record.

use super::fatal::fatal;
use crate::boot::handoff::{flags, get_handoff, wipe_boot_seed};
use crate::crypto::util::rng::{self, Device};

pub(super) fn loader_seed() {
    let Some(handoff) = get_handoff() else { return };
    let seed = handoff.rng.seed32;
    if seed == [0; 32] {
        return;
    }
    if rng::seed_from_bootloader(&seed).is_err() {
        fatal("crypto: the loader seed was refused", "entropy unavailable");
    }
    if handoff.has_flag(flags::RNG_FIRMWARE) {
        rng::vouch(Device::Firmware, &seed);
    }
    wipe_boot_seed();
}
