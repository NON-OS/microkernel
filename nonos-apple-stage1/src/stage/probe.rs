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

//! Try the map on a spare core before the booting core takes it
//! (probe_core.rs), and say how it went: one that hangs costs that core, and
//! the boot stops with a word instead of hanging on it.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use super::probe_core::STAGE1_PROBE;
use crate::cpu::{SCTLR_C, SCTLR_I, SCTLR_M};
use crate::entry_wait::STAGE1_CORES;
use crate::fbcon::Console;
use crate::{mmu, CORES, STAGE1_CHECKIN, STAGE1_SPIN};

extern "C" {
    fn stage1_probe();
}

/// The map: TTBR0 and TCR.
type Map = (u64, u64);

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

/// Run `map` with `bits` on core `i`; the record it left.
fn once(i: usize, map: Map, bits: u64) -> [u64; 10] {
    let rec = [map.0, map.1, mmu::MAIR, bits, 0, 0, 0, 0, reg(0), 0];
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

/// `map` with the caches off, then on, each on a spare core that took no
/// exception: the map once a core came back from it with the caches on, or
/// when there is none to ask.
fn choose(con: &mut Option<Console>, map: Map) -> Option<Map> {
    let mut lost = [false; CORES];
    let mut chosen = None;
    for (bits, what) in [(SCTLR_M, &b"4K MMU"[..]), (SCTLR_M | SCTLR_C | SCTLR_I, b"4K caches")] {
        // SAFETY: a core writes its check-in once; a read.
        let up = |i: usize| unsafe { read_volatile(addr_of!(STAGE1_CHECKIN[i])) } != 0;
        // SAFETY: the MMU is off here, so this reads the words the core left.
        let sound =
            |i: usize| unsafe { read_volatile(addr_of!(STAGE1_CORES[i])) }.fault().is_none();
        let Some(i) = (0..CORES).find(|&i| up(i) && sound(i) && !lost[i]) else {
            say(con, b"probe: no spare core\n", &[]);
            return Some(map);
        };
        let r = once(i, map, bits);
        lost[i] = r[4] != 2;
        say(con, what, &[(b" core ", i as u64), (b" state ", r[4]), (b" ESR ", r[5])]);
        say(con, b"", &[(b" FAR ", r[6]), (b" ELR ", r[7]), (b" SCTLR ", r[9])]);
        say(con, b"\n", &[]);
        if !lost[i] && bits & SCTLR_C != 0 {
            chosen = Some(map);
        }
    }
    chosen
}

/// The 4 KiB map the booting core takes, None when no spare core came back.
pub(super) fn pick(con: &mut Option<Console>, map: Map) -> Option<Map> {
    let chosen = choose(con, map);
    super::core_lines::say(con);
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
