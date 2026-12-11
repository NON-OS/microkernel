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

//! the reply of driver.xhci0 to one bulk IN poll, carrying the device bytes
//! and their count, any way it may come, read by the core
//! XhciBus::bulk_in_poll, which the NCM, ECM and AX88179 drivers' buses
//! call. Never a panic; the poll asks for no more than the caller buffer
//! and one transfer; a count is taken only from a reply to this request
//! whose length word covers it and its bytes, and those bytes are what
//! the caller gets, never more than its buffer.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_libc::{calls, forget_calls, play};
use usbnet_proofs::xhci::{XhciBus, BULK_MAX, DATA_AT, E_AGAIN, E_IO};
use usbnet_proofs::Bus;

const UNTOUCHED: u8 = 0xA5;
const SLOT: u8 = 5;
/// What the core reads a reply into: its header, status, count and data.
const CAP: usize = DATA_AT + 4 + BULK_MAX;

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// How the played controller answers: its header echoed or spoilt, a length
/// word true or not, any status, the bytes of the device, cut, or no reply.
#[derive(Clone)]
struct Answer {
    flags: u8,
    plen: u32,
    status: u32,
    cut: u16,
    payload: Vec<u8>,
}

impl Answer {
    fn to(&self, req: &[u8]) -> Option<Vec<u8>> {
        let f = self.flags;
        if f & 32 != 0 {
            return None;
        }
        let mut r = req[..20].to_vec();
        r[0] ^= f & 1;
        r[12] ^= f & 2;
        let plen = if f & 4 != 0 { self.plen } else { (4 + self.payload.len()) as u32 };
        r[16..20].copy_from_slice(&plen.to_le_bytes());
        r.extend_from_slice(&if f & 8 != 0 { self.status } else { 0 }.to_le_bytes());
        r.extend_from_slice(&self.payload);
        if f & 16 != 0 {
            r.truncate(self.cut as usize % (r.len() + 1));
        }
        Some(r)
    }
}

/// The count the framing of the reply gives, as xhci/call.rs and xhci/bulk.rs
/// document it, with the reply cut to what the core reads.
fn framed(req: &[u8], reply: Option<&[u8]>, room: usize) -> Result<Option<usize>, i32> {
    let Some(reply) = reply else { return Err(E_IO) };
    let got = &reply[..reply.len().min(CAP)];
    if got.len() < DATA_AT || word(got, 0) != word(req, 0) || word(got, 12) != word(req, 12) {
        return Err(E_IO);
    }
    let plen = word(got, 16) as usize;
    if plen < 4 || 20 + plen > got.len() {
        return Err(E_IO);
    }
    match word(got, 20) as i32 {
        0 => {}
        E_AGAIN => return Ok(None),
        status => return Err(status),
    }
    if plen - 4 < 4 {
        return Err(E_IO);
    }
    let n = (word(got, DATA_AT) & 0xFFFF) as usize;
    if n > room || plen - 4 < 4 + n {
        return Err(E_IO);
    }
    Ok(Some(n))
}

fuzz_target!(|data: &[u8]| {
    let Some((h, payload)) = data.split_first_chunk::<13>() else { return };
    let room = u16::from_le_bytes([h[1], h[2]]) as usize % (BULK_MAX + 64);
    let (plen, status, cut) = (word(h, 3), word(h, 7), u16::from_le_bytes([h[11], h[12]]));
    let a = Answer { flags: h[0], plen, status, cut, payload: payload.to_vec() };
    let played = a.clone();
    play(move |req| played.to(req));
    forget_calls();
    let mut out = vec![UNTOUCHED; room];
    let got = XhciBus { xhci: 0x4011, slot: SLOT }.bulk_in_poll(&mut out);
    let asked = calls();
    assert_eq!(asked.len(), 1, "one poll, one call");
    let req = &asked[0].req;
    let want = (room.min(BULK_MAX) as u16).to_le_bytes();
    assert_eq!(req[20..], [SLOT, 0, want[0], want[1]], "the poll asked for more than it holds");
    let reply = a.to(req);
    assert_eq!(got, framed(req, reply.as_deref(), room), "flags {:#x}", a.flags);
    match got {
        Ok(Some(n)) => {
            let reply = reply.expect("a reply");
            assert!(n <= room && n <= BULK_MAX);
            assert_eq!(out[..n], reply[DATA_AT + 4..DATA_AT + 4 + n], "bytes not the reply's");
            assert!(out[n..].iter().all(|&b| b == UNTOUCHED));
        }
        _ => assert!(out.iter().all(|&b| b == UNTOUCHED), "a refused reply was copied"),
    }
});
