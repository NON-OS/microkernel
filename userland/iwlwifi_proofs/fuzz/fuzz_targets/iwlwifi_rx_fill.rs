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

//! What the input has the firmware write before a drain: completions on the
//! used ring past the closed index, the buffers they name filled with
//! packets, and the closed index moved, all in the layout of the family.

use iwlwifi_proofs::gen3::csr::CsrLayout;
use iwlwifi_proofs::gen3::plan::{RB_SIZE, RB_STTS, RX_BUFS, RX_RING, RX_USED};
use iwlwifi_proofs::gen3::region::Region;
use iwlwifi_proofs::mem::Mem;

use super::model::Model;

/// The input, a byte at a time; zeros once it runs out.
pub struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self(data)
    }
    pub fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
    pub fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }
    pub fn spent(&self) -> bool {
        self.0.is_empty()
    }
}

/// Up to 47 completions (more than a pass), then the closed index.
pub fn round(b: &mut Bytes, ctrl: &Mem, rbs: &Mem, model: &mut Model) {
    let n = usize::from(b.byte() % 48);
    for i in 0..n {
        let at = (model.closed + i) & (RX_RING - 1);
        let v = b.byte();
        let vid = if v & 0x80 != 0 { b.u16() } else { u16::from(v % (RX_BUFS as u8 + 2)) };
        let f = b.byte();
        let flags = if f & 0x0F == 0 { f | 1 } else { f & !1 };
        put_used(ctrl, model.csr, at, vid, flags);
        if (1..=RX_BUFS as u16).contains(&vid) && f & 0x40 == 0 {
            let rb = buffer(b, model.csr);
            rbs.write(usize::from(vid - 1) * model.csr.rb_stride(), &rb);
        }
    }
    let c = b.byte();
    model.closed = (model.closed + n) & (RX_RING - 1);
    let mut closed = model.closed as u16 | u16::from(c & 0xF0) << 8;
    if c & 0x0F == 0x0F {
        closed = b.u16();
    }
    ctrl.write(RB_STTS, &closed.to_le_bytes());
}

/// Used-ring entry `at` naming `vid`: V1 `iwl_rx_completion_desc` (rbid 4,
/// flags 6), V2 the short one (rbid 0, flags 2), Gen2 a `__le32` whose low
/// 12 bits are the id and whose other bits the part may fill with anything.
fn put_used(ctrl: &Mem, csr: CsrLayout, at: usize, vid: u16, flags: u8) {
    let (size, id, fl) = match csr {
        CsrLayout::V1 => (32, 4, 6),
        CsrLayout::V2 | CsrLayout::Gen2 => (4, 0, 2),
    };
    let mut cd = vec![flags; size];
    cd[id..id + 2].copy_from_slice(&vid.to_le_bytes());
    cd[fl] = flags;
    ctrl.write(RX_USED + at * size, &cd);
}

/// One to four packets, each on a 64-byte boundary as a 22000-family part
/// lays them out: a length word (the packet, the end marker or any
/// 32 bits), command, group, sequence, then the payload. A frame
/// notification may get an MPDU length that fits and good status bits.
fn buffer(b: &mut Bytes, csr: CsrLayout) -> Vec<u8> {
    let mut rb = Vec::new();
    for _ in 0..=b.byte() % 4 {
        rb.resize(rb.len().next_multiple_of(64), 0);
        let sel = b.byte();
        let cmd = if sel & 3 != 3 { 0xC1 } else { b.byte() };
        let group = [0, 1, 0, b.byte()][usize::from(sel >> 2 & 3)];
        let seq = b.u16() | if sel & 0x10 != 0 { 0x8000 } else { 0 };
        let mut payload: Vec<u8> = (0..usize::from(b.u16()) % 1200).map(|_| b.byte()).collect();
        let desc = if csr == CsrLayout::Gen2 { 48 } else { 64 };
        if sel & 0x20 != 0 && payload.len() >= desc {
            let cut = usize::from(b.byte() % 8);
            let fits = (payload.len() - desc).saturating_sub(cut) as u16;
            payload[..2].copy_from_slice(&fits.to_le_bytes());
            payload[12] |= 3;
        }
        let word = match sel >> 6 {
            0 | 1 => (payload.len() + 4) as u32,
            2 => 0x5555_0000,
            _ => u32::from_le_bytes([b.byte(), b.byte(), b.byte(), b.byte()]),
        };
        rb.extend_from_slice(&word.to_le_bytes());
        rb.extend_from_slice(&[cmd, group]);
        rb.extend_from_slice(&seq.to_le_bytes());
        rb.extend_from_slice(&payload);
    }
    rb.truncate(RB_SIZE);
    rb
}
