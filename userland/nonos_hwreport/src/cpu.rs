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

//! The line of the processor: its vendor string and signature, and the feature
//! words of the leaves that say what it can run. Leaf 3, the processor
//! serial number some parts once carried, has no field here, so it cannot
//! reach the report.
//!
//! ```text
//! cpu <vendor, 24 hex> <leaf 1 eax> l1=<ecx>.<edx> l7=<ebx>.<ecx>.<edx> x1=<ecx>.<edx>
//! ```

use crate::parse_fields::hex;
use crate::sink::Sink;

/// The answers of CPUID, as read on the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cpu {
    /// Leaf 0 EBX, EDX and ECX bytes, in that order: "GenuineIntel".
    pub vendor: [u8; 12],
    /// The EAX of Leaf 1: stepping, model and family.
    pub signature: u32,
    pub leaf1: [u32; 2],
    pub leaf7: [u32; 3],
    pub ext1: [u32; 2],
}

/// The line written to `out`; true if it did not fit.
pub fn line(c: &Cpu, out: &mut Sink) -> bool {
    out.bytes(b"cpu ");
    for b in c.vendor {
        out.hex(u64::from(b), 2);
    }
    out.bytes(b" ").hex(u64::from(c.signature), 8);
    words(out, b" l1=", &c.leaf1);
    words(out, b" l7=", &c.leaf7);
    words(out, b" x1=", &c.ext1);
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

/// A `cpu` line fields after the kind, checked as the writer prints them.
pub(crate) fn ok(w: &[u8]) -> bool {
    let f: [&[u8]; 5] = {
        let mut it = w.split(|b| *b == b' ');
        let (Some(a), Some(b), Some(c), Some(d), Some(e), None) =
            (it.next(), it.next(), it.next(), it.next(), it.next(), it.next())
        else {
            return false;
        };
        [a, b, c, d, e]
    };
    hex(f[0], 24) && hex(f[1], 8) && tagged(f[2], b"l1=", 2) && tagged(f[3], b"l7=", 3) && tagged(f[4], b"x1=", 2)
}

fn tagged(w: &[u8], tag: &[u8], n: usize) -> bool {
    let Some(rest) = w.strip_prefix(tag) else { return false };
    let parts = rest.split(|b| *b == b'.');
    let mut count = 0;
    for p in parts {
        if !hex(p, 8) {
            return false;
        }
        count += 1;
    }
    count == n
}
