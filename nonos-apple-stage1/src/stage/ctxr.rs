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

//! Say the Apple read-only and execute ranges (CTRR, and on M4 and later
//! CTXR), whose bounds hold once the MMU is on: code outside an execute
//! range is not fetched, which would stop the stage with nothing drawn.
//! The encodings are the ones m1n1 cpu_regs.h names.

use core::arch::asm;

use crate::core_state::{Ranges, RANGES};
use crate::fbcon::Console;

macro_rules! read {
    ($reg:literal) => {{
        let v: u64;
        // SAFETY: reading an Apple range register at EL2 has no effect; on
        // a core without it the read traps to the exception report.
        unsafe { asm!(concat!("mrs {}, ", $reg), out(reg) v, options(nomem, nostack)) };
        v
    }};
}

const NAMES: [&[u8]; RANGES] = [b"CTRR C", b"CTRR D", b"CTXR A", b"CTXR B", b"CTXR C", b"CTXR D"];

/// Each range: lower, upper, control. entry_wait.rs reads the same, in this
/// order, on the other cores.
fn ranges() -> Ranges {
    [
        [read!("s3_0_c11_c0_0"), read!("s3_0_c11_c0_1"), read!("s3_0_c11_c1_4")],
        [read!("s3_0_c11_c0_2"), read!("s3_0_c11_c0_3"), read!("s3_0_c11_c1_5")],
        [read!("s3_0_c11_c2_2"), read!("s3_0_c11_c2_3"), read!("s3_0_c11_c5_2")],
        [read!("s3_0_c11_c2_4"), read!("s3_0_c11_c2_5"), read!("s3_0_c11_c5_3")],
        [read!("s3_0_c11_c2_6"), read!("s3_0_c11_c2_7"), read!("s3_0_c11_c5_4")],
        [read!("s3_0_c11_c3_0"), read!("s3_0_c11_c3_1"), read!("s3_0_c11_c5_5")],
    ]
}

/// Whether this is an Apple core (MIDR implementer 0x61).
fn apple() -> bool {
    let midr: u64;
    // SAFETY: reading MIDR_EL1 has no effect.
    unsafe { asm!("mrs {}, midr_el1", out(reg) midr, options(nomem, nostack, preserves_flags)) };
    midr >> 24 & 0xff == 0x61
}

/// The ranges as the booting core reads them, on an Apple core.
pub(super) fn read_all() -> Option<Ranges> {
    apple().then(ranges)
}

/// On an Apple core, every range bound: no mapping may cross one.
pub(super) fn cuts() -> Option<[u64; 2 * RANGES]> {
    let all = read_all()?;
    Some(core::array::from_fn(|i| all[i / 2][i % 2]))
}

/// The range at place `i`, on the line being written.
pub(super) fn say_range(c: &mut Console, i: usize, [lwr, upr, ctl]: [u64; 3]) {
    c.write(NAMES[i]);
    c.write(b" ");
    c.hex(lwr);
    c.write(b"..");
    c.hex(upr);
    c.write(b" ctl ");
    c.hex(ctl);
}

/// On an Apple core, two ranges a line.
pub(super) fn say(con: &mut Option<Console>) {
    let (Some(all), Some(c)) = (read_all(), con) else { return };
    for (i, range) in all.into_iter().enumerate() {
        say_range(c, i, range);
        c.write(if i % 2 == 1 { b"\n" } else { b"   " });
    }
}
