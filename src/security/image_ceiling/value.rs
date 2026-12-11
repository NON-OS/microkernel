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

//! The baked image capability ceiling: `ceiling` reads the 8-byte value
//! staged by build.rs, masked to known capabilities, and reads as
//! unrestricted only in development builds; release builds assert it is set.

use crate::capabilities::Capability;

// Staged by build.rs: the ceiling file of the image when it ships one, otherwise,
// in a development build only, the unset default that reads back as
// unrestricted.
const BAKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/image_capability_ceiling.bin"));

/// Const because `ceiling` sits on the token mint path.
const fn unrestricted() -> u64 {
    let caps = Capability::all();
    let mut bits = 0u64;
    let mut i = 0;
    while i < caps.len() {
        bits |= caps[i].bit();
        i += 1;
    }
    bits
}

const UNRESTRICTED: u64 = unrestricted();

/// Whether the staged ceiling is one a production or release kernel may run
/// under: eight bytes and not zero. build.rs refuses such a build first
/// (build_ceiling_rule.rs); this holds the kernel to the bytes it actually
/// embeds, whatever staged them.
const fn baked_is_set() -> bool {
    if BAKED.len() != 8 {
        return false;
    }
    let mut i = 0;
    while i < 8 {
        if BAKED[i] != 0 {
            return true;
        }
        i += 1;
    }
    false
}

#[cfg(any(feature = "nonos-production", feature = "nonos-release"))]
const _: () = assert!(
    baked_is_set(),
    "a production or release kernel has no unrestricted image ceiling: stage an 8-byte, non-zero ceiling"
);

/// The most authority any capsule in this image may hold.
///
/// An unset ceiling, a file that is not eight bytes or is zero, reads as
/// unrestricted only in a development build; a production or release build
/// does not compile with one (`baked_is_set`).
pub const fn ceiling() -> u64 {
    if !baked_is_set() {
        return UNRESTRICTED;
    }
    let declared = u64::from_le_bytes([
        BAKED[0], BAKED[1], BAKED[2], BAKED[3], BAKED[4], BAKED[5], BAKED[6], BAKED[7],
    ]);
    declared & UNRESTRICTED
}

/*
 * A release image is built from a trust set that carries its ceiling (the
 * nix build writes one per profile, tools/nix/image.nix), and is held one
 * step further than the assertion above: a ceiling that names every
 * capability bounds nothing, so a staging mistake that wrote one would widen
 * the limit of every capsule without a word (NKA-2026-023). Such a release does
 * not compile.
 */
#[cfg(feature = "nonos-release")]
const _: () = assert!(
    BAKED.len() == 8 && is_restricted(),
    "nonos-release needs an image capability ceiling: nonos-data/trust/policy/image_capability_ceiling.bin is missing, not 8 bytes, zero or every capability"
);

/// Lets a verifier tell a deliberate restriction from a default.
pub const fn is_restricted() -> bool {
    ceiling() != UNRESTRICTED
}
