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

//! Whether the SME unit of this core computes a 4-way int8 SMOPA as the
//! architecture defines it: weight row 1 alone set, every activation set,
//! so ZA row 1 must read 4 in each of its sixteen columns and row 0 must
//! read 0. QEMU 8.2 puts the products in row 0 odd columns instead, and
//! no comparison of tile products against another class means anything
//! there. The fixture, as QEMU 8.2 runs it: expected row 0 all 0 and row 1
//! all 4; observed row 0 0,4,0,4,... and row 1 all 0.

use core::arch::asm;

/// ZA rows 0 and 1 after the one SMOPA of the probe.
pub fn rows() -> ([i32; 16], [i32; 16]) {
    let mut w = [0i8; 64];
    w[4..8].copy_from_slice(&[1, 1, 1, 1]);
    let a = [1i8; 64];
    let mut c = [0i32; 32];
    // SAFETY: SME is offered to this task (the SME test before it opened
    // it); the block enters and leaves streaming mode itself, reads 64
    // bytes from each of `w` and `a`, writes the first two ZA rows (32
    // words) to `c`, and declares every vector and predicate it touches.
    unsafe {
        asm!(
            ".arch_extension sme",
            "smstart",
            "ptrue p0.b, vl64",
            "ptrue p1.s, vl16",
            "zero {{za}}",
            "ld1b {{z0.b}}, p0/z, [{w}]",
            "ld1b {{z1.b}}, p0/z, [{a}]",
            "smopa za0.s, p0/m, p0/m, z0.b, z1.b",
            "mov w12, #0",
            "st1w {{za0h.s[w12, 0]}}, p1, [{c}]",
            "add {c}, {c}, #64",
            "mov w12, #1",
            "st1w {{za0h.s[w12, 0]}}, p1, [{c}]",
            "smstop",
            w = in(reg) w.as_ptr(), a = in(reg) a.as_ptr(), c = inout(reg) c.as_mut_ptr() => _,
            out("w12") _, out("p0") _, out("p1") _, out("ffr") _,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _,
            out("v6") _, out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _,
            out("v18") _, out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _,
            out("v30") _, out("v31") _,
            options(nostack),
        );
    }
    let (mut r0, mut r1) = ([0i32; 16], [0i32; 16]);
    r0.copy_from_slice(&c[..16]);
    r1.copy_from_slice(&c[16..]);
    (r0, r1)
}

/// Whether `rows` are those of the architecture: row 0 all 0, row 1 all 4.
pub fn architectural((r0, r1): &([i32; 16], [i32; 16])) -> bool {
    r0.iter().all(|v| *v == 0) && r1.iter().all(|v| *v == 4)
}
