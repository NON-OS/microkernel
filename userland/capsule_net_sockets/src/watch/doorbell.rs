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

//! The doorbell a waiter thread receives, and the ARM reply that carries the
//! same set: its layout and its writing. Reading it is doorbell_read.rs,
//! which a service that only writes doorbells (net.core) does not mount.
//!
//! ```text
//! 0   magic   u32  "NRDY"
//! 4   version u16  1
//! 6   port    u32  the service's port, so one waiter can hold several
//! 10  seq     u64  the ARM that acknowledges this doorbell names it
//! 18  count   u16  entries that follow
//! 20  more    u8   1 when the service holds more than fitted
//! 21  pad     u8   0
//! 22  entries count x { token u64, bits u32 }, little endian
//! ```

use super::table::Ready;

pub const MAGIC: u32 = u32::from_le_bytes(*b"NRDY");
pub const VERSION: u16 = 1;
pub const HEADER: usize = 22;
pub const ENTRY: usize = 12;
/// The most entries one doorbell carries: the header and 340 entries make
/// 4102 bytes, one page and a header's worth, well inside an IPC message.
pub const MAX_ENTRIES: usize = 340;

/// Write a doorbell for `entries` into `out`; the bytes written.
pub fn encode(port: u32, seq: u64, more: bool, entries: &[Ready], out: &mut [u8]) -> Option<usize> {
    if entries.len() > MAX_ENTRIES {
        return None;
    }
    let len = HEADER + entries.len() * ENTRY;
    let out = out.get_mut(..len)?;
    out[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    out[4..6].copy_from_slice(&VERSION.to_le_bytes());
    out[6..10].copy_from_slice(&port.to_le_bytes());
    out[10..18].copy_from_slice(&seq.to_le_bytes());
    out[18..20].copy_from_slice(&(entries.len() as u16).to_le_bytes());
    out[20] = u8::from(more);
    out[21] = 0;
    for (e, at) in entries.iter().zip((HEADER..).step_by(ENTRY)) {
        out[at..at + 8].copy_from_slice(&e.token.to_le_bytes());
        out[at + 8..at + 12].copy_from_slice(&u32::from(e.bits).to_le_bytes());
    }
    Some(len)
}
