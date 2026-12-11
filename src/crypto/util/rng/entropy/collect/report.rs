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

//! `report_entropy_sources`: prints one boot line naming the sources the
//! RNG was seeded from (CPU entropy, CPU random, vouched firmware seed),
//! naming an unvouched loader seed apart.

use super::super::hardware::{has_cpu_entropy, has_cpu_random};
use super::super::state::BOOTLOADER_ENTROPY_PROVIDED;
use super::super::vouched::{vouched, Device};
use core::sync::atomic::Ordering;

/// One boot line naming every source the RNG was seeded from, so a board
/// whose only entropy is a firmware seed says so rather than leaving it to
/// be guessed from what it lacks. The bytes of the entropy capsule come later
/// and are never enough alone, so they are not one of these. A loader seed
/// no device vouched for is named apart: it is mixed in, never counted.
pub fn report_entropy_sources() {
    let firmware = vouched(Device::Firmware);
    let sources: [(bool, &[u8]); 3] = [
        (has_cpu_entropy(), b" cpu-entropy-instruction"),
        (has_cpu_random(), b" cpu-random-instruction"),
        (firmware, b" firmware-seed"),
    ];
    let mut line = crate::sys::serial::Line::new();
    line.str(b"[RNG] seeded from:");
    for (_, name) in sources.iter().filter(|(present, _)| *present) {
        line.str(name);
    }
    if sources.iter().all(|(present, _)| !present) {
        line.str(b" no source a device vouches for");
    }
    if !firmware && BOOTLOADER_ENTROPY_PROVIDED.load(Ordering::Acquire) {
        line.str(b" (loader seed mixed in, not counted)");
    }
    line.end();
}
