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

//! driver.xhci0 as usbnet_xhci_replies plays it, and the reading of its
//! replies the core documents (xhci/call.rs, control.rs, interrupt.rs,
//! bulk.rs, interrupt_out.rs) that the target holds XhciBus to.

use super::*;

pub fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

pub fn half(b: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([b[at], b[at + 1]]))
}

/// How the played controller answers: its header echoed or spoilt, a length
/// word true or not, any status, a count word that matches the bytes after
/// it or the input, the data, cut, or no reply at all.
#[derive(Clone)]
pub struct Answer {
    pub flags: u8,
    pub plen: u32,
    pub status: u32,
    pub cut: u16,
    pub payload: Vec<u8>,
}

impl Answer {
    /// The reply to `req`; `count` is the bytes a matching count word
    /// covers, and `word_len` the length of the count word (2 or 4).
    pub fn to(&self, req: &[u8], count: usize, word_len: usize) -> Option<Vec<u8>> {
        let f = self.flags;
        if f & 32 != 0 {
            return None;
        }
        let mut data = self.payload.clone();
        if f & 64 != 0 && data.len() >= word_len {
            data[..2].copy_from_slice(&(count as u16).to_le_bytes());
        }
        let mut r = req[..20].to_vec();
        r[0] ^= f & 1;
        r[12] ^= f & 2;
        let plen = if f & 4 != 0 { self.plen } else { (4 + data.len()) as u32 };
        r[16..20].copy_from_slice(&plen.to_le_bytes());
        r.extend_from_slice(&if f & 8 != 0 { self.status } else { 0 }.to_le_bytes());
        r.extend_from_slice(&data);
        if f & 16 != 0 {
            r.truncate(usize::from(self.cut) % (r.len() + 1));
        }
        Some(r)
    }
}

/// The data length of a reply after the status word and the bytes received.
pub type Got = Result<(usize, Vec<u8>), i32>;

/// What xhci/call.rs makes of `reply` to `req`, read into `cap` bytes: the
/// data length after the status word, and the bytes received. E_IO with no
/// reply, short of a header and status, another request or a foreign
//those of / one, or a length word below the status or past what came; a status
/// other than 0 as it is.
pub fn called(req: &[u8], reply: Option<&[u8]>, cap: usize) -> Got {
    let Some(reply) = reply else { return Err(E_IO) };
    let got = &reply[..reply.len().min(cap)];
    if got.len() < DATA_AT || word(got, 0) != word(req, 0) || word(got, 12) != word(req, 12) {
        return Err(E_IO);
    }
    let plen = word(got, 16) as usize;
    if plen < 4 || 20 + plen > got.len() {
        return Err(E_IO);
    }
    match word(got, 20) as i32 {
        0 => Ok((plen - 4, got.to_vec())),
        status => Err(status),
    }
}

/// The request header the core sends for `op` with `body`.
pub fn sent(req: &[u8], op: u16, body: &[u8]) {
    assert_eq!(word(req, 0), 0x4E58_4843, "driver.xhci0's magic");
    assert_eq!(req[6..8], op.to_le_bytes(), "the op");
    assert_eq!(word(req, 16) as usize, body.len(), "the length word");
    assert_eq!(&req[20..], body, "the body");
}

/// The body of a control transfer: the slot, the setup packet, its length.
pub fn setup_body(s: &Setup, len: usize) -> Vec<u8> {
    let mut b = vec![SLOT, 0, s.request_type, s.request];
    b.extend([s.value.to_le_bytes(), s.index.to_le_bytes(), (len as u16).to_le_bytes()].concat());
    b
}

/// The count the data of a reply starts with, in a `skip`-byte word: E_IO when
/// the data is shorter than the word, or the count is past `max` (what an
/// IN asked for, or what an OUT sent), or, for an IN, past the data after
/// the word.
pub fn counted(r: Got, skip: usize, max: usize, covers: bool) -> Result<Option<usize>, i32> {
    let (len, got) = r?;
    let n = if len < skip { return Err(E_IO) } else { half(&got, DATA_AT) };
    if n > max || covers && len - skip < n {
        return Err(E_IO);
    }
    Ok(Some(n))
}
