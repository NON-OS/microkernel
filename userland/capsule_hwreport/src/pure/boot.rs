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

//! The boot profile and DMA posture, read from MkProcStat `boot_flags`.
//! The bits are the procstat_header constants of libc; main.rs holds them equal
//! at compile time.

pub const HARDENED: u32 = 1 << 1;
pub const SAFE: u32 = 1 << 2;
pub const AIR_GAPPED: u32 = 1 << 3;
pub const RECOVERY: u32 = 1 << 4;
pub const DMA_UNCONFINED: u32 = 1 << 5;

const PROFILES: [(u32, &[u8]); 4] = [
    (HARDENED, b"hardened"),
    (SAFE, b"safe"),
    (AIR_GAPPED, b"air-gapped"),
    (RECOVERY, b"recovery"),
];

/// The word of the profile: `standard` when no profile bit is set, and
/// `unknown` when more than one is, which the boot menu never sets.
pub fn profile(flags: u32) -> &'static [u8] {
    let mut set = PROFILES.iter().filter(|(bit, _)| flags & bit != 0);
    match (set.next(), set.next()) {
        (None, _) => b"standard",
        (Some((_, name)), None) => name,
        (Some(_), Some(_)) => b"unknown",
    }
}

pub fn unconfined(flags: u32) -> bool {
    flags & DMA_UNCONFINED != 0
}
