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

//! The Apple ranges as the booting core reads them, then what the secondary
//! cores read of themselves: a line for the first one, with the ranges it
//! finds otherwise, and the cores that read the same on that line too, since
//! every row said here is one the log of the kernel does not get.

use core::ptr::{addr_of, read_volatile};

use super::ctxr;
use crate::core_state::{CoreState, Ranges};
use crate::entry_wait::STAGE1_CORES;
use crate::fbcon::Console;
use crate::{CORES, STAGE1_CHECKIN};

pub(super) fn say(con: &mut Option<Console>) {
    ctxr::say(con);
    let Some(c) = con else { return };
    let boot = ctxr::read_all();
    let (mut line, mut alike) = (None::<CoreState>, false);
    for i in 0..CORES {
        // SAFETY: a core writes its check-in once, with a dsb; a read.
        let mpidr = unsafe { read_volatile(addr_of!(STAGE1_CHECKIN[i])) };
        if mpidr == 0 {
            continue;
        }
        // SAFETY: the core writes its words with a dsb before the one that
        // says so, and the MMU is off here, so this reads memory.
        let state = unsafe { read_volatile(addr_of!(STAGE1_CORES[i])) };
        let id = state.foreign_id(mpidr).filter(|_| state.is_said());
        if line.is_some_and(|first| state.is_like(&first)) && id.is_none() {
            c.write(if alike { b", " } else { b"; alike " });
            alike = true;
            c.dec(i as u64);
            continue;
        }
        c.write(if line.is_some() { b"\ncore " } else { b"core " });
        c.dec(i as u64);
        say_state(c, &state, &boot);
        if let Some(id) = id {
            c.write(b", VMPIDR ");
            c.hex(id);
            c.write(b" is not its own");
        }
        (line, alike) = (Some(state), false);
    }
    if line.is_some() {
        c.write(b"\n");
    }
}

fn say_state(c: &mut Console, state: &CoreState, boot: &Option<Ranges>) {
    if let Some(fault) = state.fault() {
        c.write(b" took an exception");
        return say_words(c, [b" ESR ", b" ELR ", b" FAR "], fault);
    }
    if !state.is_said() {
        return c.write(b" said nothing of itself");
    }
    c.write(b" EL");
    c.dec(state.level());
    say_words(c, [b" SCTLR ", b" HCR "], state.el2());
    say_words(c, [b" SPRR ", b" -> ", b" GXF "], state.sprr());
    for (n, (i, range)) in boot.iter().flat_map(|boot| state.other(boot)).enumerate() {
        c.write(if n == 0 { b"; bounds differ: " } else { b", " });
        ctxr::say_range(c, i, range);
    }
}

fn say_words<const N: usize>(c: &mut Console, names: [&[u8]; N], values: [u64; N]) {
    for (name, value) in names.into_iter().zip(values) {
        c.write(name);
        c.hex(value);
    }
}
