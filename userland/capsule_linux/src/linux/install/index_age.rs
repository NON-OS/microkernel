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

//! How old a signed index is, and whether it may be taken (NKA-2026-120).
//!
//! A signature says who made an index, not when, so a party on the install
//! path can serve an older one whose dependencies the archive has since
//! replaced. The install keeps the newest index age it has taken for each
//! suite or branch, and refuses one older than that.

/// Whether an index of age `seen` may be taken when `kept` is the newest
/// taken before: the same age or newer. Nothing kept takes any.
pub fn admit(kept: Option<u64>, seen: u64) -> bool {
    kept.is_none_or(|k| seen >= k)
}

/// The age to keep after taking `seen`: it never goes down.
pub fn raised(kept: Option<u64>, seen: u64) -> u64 {
    kept.map_or(seen, |k| k.max(seen))
}

/// The age of an APKINDEX: the newest build time (`t:`) among its packages. A
/// branch only gains builds, so an older index has no newer one. None when
/// no package carries a readable build time.
pub fn newest_build(index: &[u8]) -> Option<u64> {
    let times = index.split(|b| *b == b'\n').filter_map(|line| line.strip_prefix(b"t:"));
    times.filter_map(decimal).max()
}

/// A mark as kept on disk, and read back.
pub fn encode(age: u64) -> [u8; 8] {
    age.to_le_bytes()
}

pub fn decode(raw: &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(raw.try_into().ok()?))
}

fn decimal(digits: &[u8]) -> Option<u64> {
    let ok = !digits.is_empty() && digits.len() <= 19 && digits.iter().all(u8::is_ascii_digit);
    ok.then(|| digits.iter().fold(0u64, |n, d| n * 10 + u64::from(d - b'0')))
}
