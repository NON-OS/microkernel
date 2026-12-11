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

//! SME at EL0, after the syscall proof, on aarch64. It reads the streaming
//! vector length (a core without SME refuses it, and the kernel says so),
//! turns ZA on alone, loads a pattern, yields `YIELDS` times through libc
//! (streaming mode off, so ordinary code is legal) and reads ZA back; then,
//! in one asm block, since NEON code is illegal in streaming mode, enters
//! streaming mode, loads Z0 and P0, yields by `svc` and stores them; then
//! checks TPIDR2_EL0 (tpidr2_el0.rs). Each must come back as it went.

use nonos_libc::{mk_yield, slice::bytes::debug_line};

mod tpidr2_el0;
const YIELDS: usize = 200;
/// The largest SVL a core grants (2048 bits); the capsule uses `svl` of it.
const MAX: usize = 256;
const N_MK_YIELD: u64 = 0x444c_594d;

static mut ZA_IN: [u8; MAX * MAX] = [0; MAX * MAX];
static mut ZA_OUT: [u8; MAX * MAX] = [0; MAX * MAX];

/// The streaming vector length in bytes; traps when SME is not offered.
fn svl() -> usize {
    let v: u64;
    // SAFETY: RDSVL reads a length and changes no state; refused, it traps
    // to the kernel, which ends this capsule.
    unsafe {
        core::arch::asm!(".arch_extension sme", "rdsvl {}, #1", out(reg) v, options(nomem, nostack))
    };
    v as usize
}

/// ZA on alone, its rows loaded from `rows`, across yields, then stored.
fn za_across_yields(svl: usize) -> bool {
    // SAFETY: ZA_IN and ZA_OUT are this capsule, used here alone, on
    // its one thread; each row move covers `svl` bytes of an array of MAX*MAX.
    unsafe {
        let (inp, out) =
            (core::ptr::addr_of_mut!(ZA_IN) as *mut u8, core::ptr::addr_of_mut!(ZA_OUT) as *mut u8);
        for i in 0..svl * svl {
            *inp.add(i) = (i % 251) as u8 + 1;
        }
        core::arch::asm!(".arch_extension sme", "smstart za", options(nomem, nostack));
        for row in 0..svl {
            core::arch::asm!(".arch_extension sme", "ldr za[w12, 0], [{p}]",
                in("w12") row as u32, p = in(reg) inp.add(row * svl), options(nostack));
        }
        for _ in 0..YIELDS {
            let _ = mk_yield();
        }
        for row in 0..svl {
            core::arch::asm!(".arch_extension sme", "str za[w12, 0], [{p}]",
                in("w12") row as u32, p = in(reg) out.add(row * svl), options(nostack));
        }
        core::arch::asm!(".arch_extension sme", "smstop za", options(nomem, nostack));
        (0..svl * svl).all(|i| *inp.add(i) == *out.add(i))
    }
}

/// Z0 and P0 in streaming mode across yields, all inside one asm block.
fn z_across_yields(svl: usize) -> bool {
    let (mut zin, mut zout) = ([0u8; MAX], [0u8; MAX]);
    let (mut pin, mut pout) = ([0u8; MAX / 8], [0u8; MAX / 8]);
    for i in 0..svl {
        zin[i] = (i as u8).wrapping_mul(7) ^ 0x5a;
        pin[i / 8] = (i as u8 / 8).wrapping_mul(13) | 1;
    }
    // SAFETY: the block enters and leaves streaming mode itself, runs no
    // code of the compiler in between, and each load and store covers one
    // vector or predicate of the arrays above; x8 and x0 to x5 are those of the svc.
    unsafe {
        core::arch::asm!(
            ".arch_extension sme",
            "smstart sm",
            "ldr z0, [{zi}]",
            "ldr p0, [{pi}]",
            "2:",
            "mov x8, {nr}",
            "svc #0",
            "subs {n}, {n}, #1",
            "b.ne 2b",
            "str z0, [{zo}]",
            "str p0, [{po}]",
            "smstop sm",
            zi = in(reg) zin.as_ptr(), pi = in(reg) pin.as_ptr(),
            zo = in(reg) zout.as_mut_ptr(), po = in(reg) pout.as_mut_ptr(),
            n = inout(reg) YIELDS => _, nr = in(reg) N_MK_YIELD,
            out("x0") _, out("x1") _, out("x2") _, out("x3") _, out("x4") _, out("x5") _, out("x8") _,
            options(nostack),
        );
    }
    zin[..svl] == zout[..svl] && pin[..svl / 8] == pout[..svl / 8]
}

pub fn run() {
    let _ = debug_line(b"[SME-EL0] trying SME at EL0\n");
    let n = svl();
    if n == 0 || n > MAX || !n.is_power_of_two() {
        let _ = debug_line(b"[SME-EL0] FAIL svl\n");
        return;
    }
    let (za, z, tp) = (za_across_yields(n), z_across_yields(n), tpidr2_el0::kept());
    let _ = debug_line(match (za, z, tp) {
        (true, true, true) => {
            b"[SME-EL0] PASS za, z0, p0 and tpidr2 kept across yields\n".as_slice()
        }
        (false, ..) => b"[SME-EL0] FAIL za\n".as_slice(),
        (true, false, _) => b"[SME-EL0] FAIL z0 or p0\n".as_slice(),
        (true, true, false) => b"[SME-EL0] FAIL tpidr2\n".as_slice(),
    });
}
