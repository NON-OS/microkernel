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

//! Zkr `seed` CSR (RISC-V Scalar Cryptography, 4.1), the hart entropy
//! source, read the way RDSEED is on x86_64: a draw is the conditioner
//! output, fit to seed a DRBG.
//!
//! S-mode may read it only when machine mode set `mseccfg.SSEED`, which
//! OpenSBI does on a hart with Zkr, so its presence is taken from the
//! device tree `riscv,isa` (`cpu::caps::has_zkr`). Each read returns
//! OPST in bits 31:30 and, with ES16, 16 bits of entropy in 15:0. BIST and
//! WAIT are retried within a budget; DEAD is a source that has failed, and
//! answers no more.

mod opst;

pub use opst::{word, Opst};

/// Reads of one 16-bit draw before the source counts as busy.
const BUDGET: usize = 256;

pub fn has_seed() -> bool {
    crate::arch::riscv64::cpu::caps::has_zkr()
}

fn read_seed() -> u64 {
    let v: u64;
    // SAFETY: `seed` (CSR 0x015) must be written to be read; writing x0 is
    // the specified read. The caller has checked Zkr is present.
    unsafe { core::arch::asm!("csrrw {}, 0x015, x0", out(reg) v, options(nostack)) };
    v
}

fn draw16() -> Option<u16> {
    for _ in 0..BUDGET {
        match word(read_seed()) {
            (Opst::Es16, bits) => return Some(bits),
            (Opst::Dead, _) => return None,
            _ => core::hint::spin_loop(),
        }
    }
    None
}

/// 64 bits of entropy, four draws; None when the source is busy past its
/// budget or dead.
///
/// # Safety
/// Only on a hart with Zkr, whose machine mode set `mseccfg.SSEED`.
pub unsafe fn seed_u64() -> Option<u64> {
    let mut v = 0u64;
    for _ in 0..4 {
        v = (v << 16) | u64::from(draw16()?);
    }
    Some(v)
}
