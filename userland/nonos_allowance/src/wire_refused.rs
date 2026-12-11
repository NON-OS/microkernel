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

//! REFUSED on the wire of the keyring: the first number a reader wants, and the
//! refusals from it on.

use alloc::vec::Vec;

use crate::log::{Log, Refused};

/// The first number of REFUSED wanted.
pub fn parse_refused(b: &[u8]) -> Option<u32> {
    b.try_into().ok().map(u32::from_le_bytes)
}

/// REFUSED reply: every kept refusal numbered `from` or later.
pub fn put_refused(log: &Log, from: u32) -> Vec<u8> {
    let wanted: Vec<&Refused> = log.iter().filter(|r| r.number >= from).collect();
    let mut out = Vec::with_capacity(1 + wanted.len() * ENTRY);
    // The log keeps at most 64, which a u8 count always holds.
    out.push(wanted.len() as u8);
    for r in wanted {
        out.extend_from_slice(&r.number.to_le_bytes());
        out.extend_from_slice(&r.agent);
        out.extend_from_slice(&r.recipient);
        out.extend_from_slice(&r.amount.to_le_bytes());
        out.push(r.why as u8);
    }
    out
}

const ENTRY: usize = 4 + 32 + 20 + 16 + 1;
