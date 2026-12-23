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

//! The backup file held to an outside vector and to every way it can be
//! changed: a byte flipped anywhere, cut at any length, a cost outside the
//! bounds, a wrong password, and two saves that must share nothing.

extern crate std;

use alloc::vec::Vec;

use nonos_lock::argon2::Params;

mod changed;
mod jobs;
mod kat;
mod layouts;
mod power;
mod rules;
mod wires;

/// The cost the tests save at: the bounds' memory, their fewest passes.
pub const TEST: Params = Params { m_kib: 65_536, t: 3, p: 1 };
/// 24 December 2026.
pub const DAY: u32 = 20_811;
pub const PASSWORD: &[u8] = b"correct horse battery";

/// The common test phrase, 23 times "abandon" then "art".
pub fn words() -> Vec<u8> {
    let mut w: Vec<u8> = Vec::new();
    for _ in 0..23 {
        w.extend_from_slice(b"abandon ");
    }
    w.extend_from_slice(b"art");
    w
}

pub fn salt(seed: u8) -> [u8; 32] {
    core::array::from_fn(|i| (i as u8).wrapping_add(seed.wrapping_mul(97)))
}

pub fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// A file of the test phrase under `salt(seed)`.
pub fn file(seed: u8) -> Vec<u8> {
    crate::seal(&words(), PASSWORD, &salt(seed), (&[0x5a; 4], DAY), TEST, &mut || {}).unwrap()
}
