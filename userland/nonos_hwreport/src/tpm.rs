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

//! The line of the TPM: who made it and its firmware, as MkTpmVendor answers
//! (TPM_PT_MANUFACTURER through TPM_PT_FIRMWARE_VERSION_2). Every field is
//! a 32-bit word in hex; the vendor string is a model name, and the line has
//! no field for an endorsement key or any other per-part identity.
//!
//! ```text
//! tpm <manufacturer> v=<w1>.<w2>.<w3>.<w4> type=<w> fw=<w1>.<w2>
//! ```

use crate::parse_fields::hex;
use crate::sink::Sink;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tpm {
    pub manufacturer: u32,
    pub vendor: [u32; 4],
    pub kind: u32,
    pub firmware: [u32; 2],
}

impl Tpm {
    /// From the eight words of MkTpmVendor, in its order.
    pub fn from_words(w: [u32; 8]) -> Self {
        Tpm { manufacturer: w[0], vendor: [w[1], w[2], w[3], w[4]], kind: w[5], firmware: [w[6], w[7]] }
    }
}

pub fn line(t: &Tpm, out: &mut Sink) -> bool {
    out.bytes(b"tpm ").hex(u64::from(t.manufacturer), 8);
    words(out, b" v=", &t.vendor);
    words(out, b" type=", &[t.kind]);
    words(out, b" fw=", &t.firmware);
    out.bytes(b"\n").full()
}

fn words(out: &mut Sink, tag: &[u8], w: &[u32]) {
    out.bytes(tag);
    for (i, v) in w.iter().enumerate() {
        if i > 0 {
            out.bytes(b".");
        }
        out.hex(u64::from(*v), 8);
    }
}

pub(crate) fn ok(w: &[u8]) -> bool {
    let mut it = w.split(|b| *b == b' ');
    let (Some(m), Some(v), Some(t), Some(f), None) = (it.next(), it.next(), it.next(), it.next(), it.next()) else {
        return false;
    };
    hex(m, 8) && tagged(v, b"v=", 4) && tagged(t, b"type=", 1) && tagged(f, b"fw=", 2)
}

fn tagged(w: &[u8], tag: &[u8], n: usize) -> bool {
    let Some(rest) = w.strip_prefix(tag) else { return false };
    let mut count = 0;
    for p in rest.split(|b| *b == b'.') {
        if !hex(p, 8) {
            return false;
        }
        count += 1;
    }
    count == n
}
