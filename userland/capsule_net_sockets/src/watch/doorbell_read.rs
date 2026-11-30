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
//! Reading a doorbell (doorbell.rs has the layout), for whoever receives
//! one: net.sockets from net.core, and every client library from
//! net.sockets. Refuses rather than guesses: a short buffer, a wrong magic
//! or version, more entries than fit or than are present, flags it does
//! not know, and entries with no bits or bits outside the four defined.

use super::doorbell::{ENTRY, HEADER, MAGIC, MAX_ENTRIES, VERSION};
use super::table::Ready;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub port: u32,
    pub seq: u64,
    pub count: u16,
    pub more: bool,
}

/// Why bytes are not a doorbell. A client drops the message and resyncs
/// with ARM; it never guesses at a partial one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bad {
    Short,
    Magic,
    Version,
    TooMany,
    Truncated,
    Flags,
}

/// Read a doorbell's header and check every entry it names is present.
pub fn decode_header(buf: &[u8]) -> Result<Header, Bad> {
    let h = buf.get(..HEADER).ok_or(Bad::Short)?;
    if u32::from_le_bytes([h[0], h[1], h[2], h[3]]) != MAGIC {
        return Err(Bad::Magic);
    }
    if u16::from_le_bytes([h[4], h[5]]) != VERSION {
        return Err(Bad::Version);
    }
    let count = u16::from_le_bytes([h[18], h[19]]);
    if usize::from(count) > MAX_ENTRIES {
        return Err(Bad::TooMany);
    }
    if h[20] > 1 || h[21] != 0 {
        return Err(Bad::Flags);
    }
    if buf.len() < HEADER + usize::from(count) * ENTRY {
        return Err(Bad::Truncated);
    }
    Ok(Header {
        port: u32::from_le_bytes([h[6], h[7], h[8], h[9]]),
        seq: u64::from_le_bytes([h[10], h[11], h[12], h[13], h[14], h[15], h[16], h[17]]),
        count,
        more: h[20] == 1,
    })
}

/// Entry `i` of a doorbell `decode_header` accepted. Bits outside the four
/// defined ones are refused rather than passed on.
pub fn entry(buf: &[u8], header: &Header, i: u16) -> Option<Ready> {
    if i >= header.count {
        return None;
    }
    let at = HEADER + usize::from(i) * ENTRY;
    let e = buf.get(at..at + ENTRY)?;
    let token = u64::from_le_bytes([e[0], e[1], e[2], e[3], e[4], e[5], e[6], e[7]]);
    let bits = u32::from_le_bytes([e[8], e[9], e[10], e[11]]);
    let bits = u8::try_from(bits).ok().filter(|b| b & !0x0F == 0 && *b != 0)?;
    Some(Ready { token, bits })
}
