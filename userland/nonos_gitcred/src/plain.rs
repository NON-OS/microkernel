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

//! An entry as sealed: every field together, so a blob opens only as the
//! entry it was sealed for, under its slot and generation.
//!
//! Layout (version 1), all integers little-endian:
//! `1 | slot u8 | generation u32 | enrolled u32 | expiry u32 |
//!  host u8+bytes | prefix u16+bytes | user u8+bytes | token u16+bytes`,
//! and nothing after.

use alloc::vec::Vec;

use crate::entry::Entry;
use crate::field;
use crate::wipe::wipe;

const VERSION: u8 = 1;

/// The longest plaintext `encode` makes: the fixed fields, the length
/// prefixes, and every field at its bound.
pub const MAX_LEN: usize =
    20 + field::HOST_MAX + field::PREFIX_MAX + field::USER_MAX + field::TOKEN_MAX;

/// The sealed plaintext for `entry` in `slot`. The caller wipes it once
/// sealed.
pub fn encode(slot: u8, entry: &Entry) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        18 + entry.host.len() + entry.prefix.len() + entry.user.len() + entry.token.len() + 6,
    );
    out.push(VERSION);
    out.push(slot);
    out.extend_from_slice(&entry.generation.to_le_bytes());
    out.extend_from_slice(&entry.enrolled_day.to_le_bytes());
    out.extend_from_slice(&entry.expiry_day.to_le_bytes());
    out.push(entry.host.len() as u8);
    out.extend_from_slice(&entry.host);
    out.extend_from_slice(&(entry.prefix.len() as u16).to_le_bytes());
    out.extend_from_slice(&entry.prefix);
    out.push(entry.user.len() as u8);
    out.extend_from_slice(&entry.user);
    out.extend_from_slice(&(entry.token.len() as u16).to_le_bytes());
    out.extend_from_slice(&entry.token);
    out
}

/// The slot and entry `bytes` hold, every field checked, or None for any
/// other layout. A token copied out of `bytes` is the caller's to wipe in
/// `bytes`; the entry wipes its own.
pub fn decode(bytes: &[u8]) -> Option<(u8, Entry)> {
    let mut r = Reader(bytes);
    if r.u8()? != VERSION {
        return None;
    }
    let slot = r.u8()?;
    let generation = r.u32()?;
    let enrolled_day = r.u32()?;
    let expiry_day = r.u32()?;
    let host = r.short()?.to_vec();
    let prefix = r.long()?.to_vec();
    let user = r.short()?.to_vec();
    let mut token = r.long()?.to_vec();
    if !r.0.is_empty() {
        wipe(&mut token);
        return None;
    }
    let entry = Entry { generation, enrolled_day, expiry_day, host, prefix, user, token };
    entry.check().ok()?;
    Some((slot, entry))
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n {
            return None;
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Some(head)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn short(&mut self) -> Option<&'a [u8]> {
        let n = self.u8()? as usize;
        self.take(n)
    }
    fn long(&mut self) -> Option<&'a [u8]> {
        let n = u16::from_le_bytes(self.take(2)?.try_into().ok()?) as usize;
        self.take(n)
    }
}
