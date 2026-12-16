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

//! What this machine has sent since boot, as the sent ledger of the net.core says:
//! the Privacy page lists every destination, so the user sees each request
//! that left. Read in pages of the OP_LIST_SENT of the IP family.

use nonos_sent_ledger::ledger::{Entry, CAP};
use nonos_sent_ledger::wire::{read_head, read_record, HEAD, PAGE, RECORD};

pub const HDR_LEN: usize = 20;
const MAGIC: u32 = 0x4E49_5034;
pub const OP_LIST_SENT: u16 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    /// Not asked yet: the Privacy page has not been opened.
    Unasked,
    /// The network stack is not running, or did not answer as it should.
    NoService,
    /// It answered: what it holds is in the rows.
    Read,
}

#[derive(Clone, Copy)]
pub struct Sent {
    pub rows: [Option<Entry>; CAP],
    pub count: usize,
    /// Destinations dropped since boot to make room for newer ones.
    pub dropped: u32,
    pub asked: Asked,
}

impl Default for Sent {
    fn default() -> Self {
        Self::new()
    }
}

impl Sent {
    pub const fn new() -> Self {
        Self { rows: [None; CAP], count: 0, dropped: 0, asked: Asked::Unasked }
    }
}

/// The request for the page that starts at entry `start`.
pub fn request(start: u32) -> [u8; HDR_LEN + 4] {
    let mut r = [0u8; HDR_LEN + 4];
    r[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    r[4..6].copy_from_slice(&1u16.to_le_bytes());
    r[6..8].copy_from_slice(&OP_LIST_SENT.to_le_bytes());
    r[12..16].copy_from_slice(&(start + 1).to_le_bytes());
    r[16..20].copy_from_slice(&4u32.to_le_bytes());
    r[HDR_LEN..].copy_from_slice(&start.to_le_bytes());
    r
}

/// Adds one answer to `sent`. Some(true) when another page follows, Some
/// (false) when this was the last, None when the answer is short, foreign
/// or refused, which leaves `sent` as NoService.
pub fn take(sent: &mut Sent, reply: &[u8]) -> Option<bool> {
    let got = (|| {
        let head = reply.get(..HDR_LEN)?;
        let magic = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
        let op = u16::from_le_bytes([head[6], head[7]]);
        let errno = u16::from_le_bytes([head[8], head[9]]);
        if magic != MAGIC || op != OP_LIST_SENT || errno != 0 {
            return None;
        }
        let page = &reply[HDR_LEN..];
        let (total, dropped, n) = read_head(page)?;
        let mut more = n == PAGE;
        for i in 0..n {
            let r = page.get(HEAD + i * RECORD..)?;
            if sent.count < CAP {
                sent.rows[sent.count] = Some(read_record(r)?);
                sent.count += 1;
            }
        }
        more &= sent.count < CAP && (sent.count as u32) < total;
        sent.dropped = dropped;
        Some(more)
    })();
    sent.asked = if got.is_some() { Asked::Read } else { Asked::NoService };
    got
}
