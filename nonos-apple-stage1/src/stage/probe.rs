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

//! Try each MMU setting on a spare core before the booting core takes one
//! (probe_core.rs), and say how each went: the boot then goes on with the
//! first setting a core came back from, instead of hanging on one.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use super::probe_core::STAGE1_PROBE;
use crate::cpu::{SCTLR_C, SCTLR_I, SCTLR_M};
use crate::fbcon::Console;
use crate::{mmu, CORES, STAGE1_CHECKIN, STAGE1_SPIN};

extern "C" {
    fn stage1_probe();
}

/// One setting: its name, TTBR0 and TCR.
pub(super) type Setting = (&'static [u8], u64, u64);

fn reg(which: u8) -> u64 {
    let v: u64;
    // SAFETY: reading HCR_EL2 or the generic counter has no effect.
    unsafe {
        match which {
            0 => core::arch::asm!("mrs {}, hcr_el2", out(reg) v, options(nomem, nostack)),
            1 => core::arch::asm!("isb", "mrs {}, cntpct_el0", out(reg) v, options(nostack)),
            _ => core::arch::asm!("mrs {}, cntfrq_el0", out(reg) v, options(nomem, nostack)),
        }
    }
    v
}

/// Run one setting with `bits` on core `i`; the record it left.
fn once(i: usize, s: &Setting, bits: u64) -> [u64; 10] {
    let rec = [s.1, s.2, mmu::MAIR, bits, 0, 0, 0, 0, reg(0), 0];
    // SAFETY: the booting core, MMU off, writes the record and the core
    // slot; the core reads them only once its slot is set, after the dsb.
    unsafe {
        write_volatile(addr_of_mut!(STAGE1_PROBE.0), rec);
        core::arch::asm!("dsb sy", options(nostack, preserves_flags));
        write_volatile(addr_of_mut!(STAGE1_SPIN[i]), stage1_probe as *const () as u64);
        core::arch::asm!("dsb sy", "sev", options(nostack, preserves_flags));
    }
    let (begin, freq) = (reg(1), reg(2));
    loop {
        // SAFETY: the core writes the record with a dsb; read uncached.
        let now = unsafe { read_volatile(addr_of!(STAGE1_PROBE.0)) };
        if now[4] >= 2 || reg(1).wrapping_sub(begin) > freq / 20 {
            return now;
        }
        core::hint::spin_loop();
    }
}

/// Try `settings` (caches off, then on) on the spare cores; the first one
/// a core took with the caches on and came back from.
fn choose(con: &mut Option<Console>, settings: &[Setting]) -> Option<(u64, u64)> {
    let mut lost = [false; CORES];
    let mut chosen = None;
    for s in settings {
        for (bits, what) in [(SCTLR_M, &b" MMU"[..]), (SCTLR_M | SCTLR_C | SCTLR_I, b" caches")] {
            // SAFETY: a core writes its check-in once; a read.
            let up = |i: usize| unsafe { read_volatile(addr_of!(STAGE1_CHECKIN[i])) } != 0;
            let Some(i) = (0..CORES).find(|&i| up(i) && !lost[i]) else {
                say(con, b"probe: no spare core\n", &[]);
                return chosen.or(Some((settings[0].1, settings[0].2)));
            };
            let r = once(i, s, bits);
            lost[i] = r[4] != 2;
            let named = [(&b" core "[..], i as u64), (b" state ", r[4]), (b" ESR ", r[5])];
            say(con, s.0, &[]);
            say(con, what, &named);
            say(con, b"", &[(b" FAR ", r[6]), (b" ELR ", r[7]), (b" SCTLR ", r[9])]);
            say(con, b"\n", &[]);
            if r[4] == 2 && bits & SCTLR_C != 0 && chosen.is_none() {
                chosen = Some((s.1, s.2));
            }
        }
    }
    chosen
}

/// The 4 KiB map `four` (TTBR0, TCR) and the 16 KiB one over RAM `[ram,
/// normal)`, tried in that order; the setting the booting core takes.
pub(super) fn pick(
    con: &mut Option<Console>,
    four: (u64, u64),
    ram: u64,
    normal: u64,
) -> Option<(u64, u64)> {
    let mut tried: [Setting; 2] = [(b"4K", four.0, four.1); 2];
    let mut n = 1;
    if let Some(t) = super::map16::build(ram, normal) {
        let tcr = super::map16::tcr(crate::cpu::e2h(), crate::cpu::pa_range());
        tried[1] = (b"16K", t, tcr);
        n = 2;
    }
    let chosen = choose(con, &tried[..n]);
    super::ctxr::say(con);
    chosen
}

fn say(con: &mut Option<Console>, what: &[u8], values: &[(&[u8], u64)]) {
    let Some(c) = con else { return };
    c.write(what);
    for (name, v) in values {
        c.write(name);
        c.hex(*v);
    }
}
