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

//! The words of an enrol ask: the caps of a release root by name, as the
//! strip shows them. Pure, naming nothing outside this file, so kernel_proofs
//! holds every set of caps to its words and the longest line to the strip.

/// Each capability a release root may hold, with its bit as abi/caps.toml
/// numbers it. Their union is the local ceiling, which describe.rs asserts,
/// and an enrol ask is refused before it is shown for any other bit.
pub const NAMED: [(u64, &[u8]); 4] =
    [(1 << 0, b"CoreExec"), (1 << 3, b"IPC"), (1 << 4, b"Memory"), (1 << 6, b"FileSystem")];

/// Shown for a root that holds no caps.
pub const NONE: &[u8] = b"none";

/// The fixed words of the line, around the app, the release, the caps and
/// the root prefix (describe.rs).
pub const WORDS: [&[u8]; 4] =
    [b"Install \"", b"\" release ", b" from another machine, caps ", b", root "];

/// The names of every bit of `caps`, lowest first, and how many; None when a
/// bit has no name here, so the strip never shows fewer caps than the root
/// holds.
pub fn cap_names(caps: u64) -> Option<([&'static [u8]; 4], usize)> {
    let mut out: [&'static [u8]; 4] = [b""; 4];
    let mut n = 0;
    let mut rest = caps;
    for (bit, name) in NAMED {
        if caps & bit != 0 {
            out[n] = name;
            n += 1;
            rest &= !bit;
        }
    }
    (rest == 0).then_some((out, n))
}

/// The longest line an enrol ask can show: an app of `app_max` bytes, a
/// release of twenty digits, every cap, and the prefix as `0x` and sixteen
/// digits. The strip holds a line this long whole.
pub const fn longest(app_max: usize) -> usize {
    let mut caps = 0;
    let mut i = 0;
    while i < NAMED.len() {
        caps += NAMED[i].1.len() + if i + 1 < NAMED.len() { 2 } else { 0 };
        i += 1;
    }
    WORDS[0].len() + app_max + WORDS[1].len() + 20 + WORDS[2].len() + caps + WORDS[3].len() + 18
}
