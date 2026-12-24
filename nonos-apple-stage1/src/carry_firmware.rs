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

//! The device firmware the installer appends after the boot evidence, taken
//! from the macOS of the user (docs/apple/firmware.md): the manifest, then
//! the file of the trackpad, each a block as carry_evidence.rs has them.
//! Without them the trackpad is off and all else runs, so nothing here stops
//! the boot: a block that does not hold is not there.
//!
//! Nothing here trusts a block: the kernel holds the file to the manifest.

use crate::carry::HEADER_LEN;
use crate::carry_evidence::{block, pad};
use crate::firmware_modules::{MAX_FILE, MAX_MANIFEST};

/// What starts the block of the manifest.
pub const MANIFEST: [u8; 8] = *b"NONOSFWM";
/// What starts the block of the trackpad file.
pub const TRACKPAD: [u8; 8] = *b"NONOSFWT";

/// Where each block lies, its bytes only, and where the last one ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Firmware {
    pub manifest: Option<(u64, u64)>,
    pub trackpad: Option<(u64, u64)>,
    pub end: u64,
}

/// The blocks after `after`, the end of the evidence, below `top`; `header`
/// reads the 16 bytes at an eight-aligned address the caller has bounded.
pub fn find(after: u64, top: u64, header: impl Fn(u64) -> [u8; HEADER_LEN as usize]) -> Firmware {
    let mut f = Firmware { end: after, ..Firmware::default() };
    let kinds = [(MANIFEST, MAX_MANIFEST), (TRACKPAD, MAX_FILE)];
    for (slot, (magic, max)) in [&mut f.manifest, &mut f.trackpad].into_iter().zip(kinds) {
        let Some(next) = pad(f.end) else { break };
        if let Ok(Some((at, len))) = block(next, top, magic, max, &header) {
            *slot = Some((at, len));
            f.end = at + len;
        }
    }
    f
}
