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

//! MkMprotect asked for what it refuses, each on a page of this capsule:
//! execute gained, write on a page that runs, write with execute, write on
//! the clock page every capsule shares, write on the RELRO span the loader
//! sealed, and a page not mapped. Each is refused before any page changes
//! (`src/syscall/microkernel/memory/protect_rule.rs`). A page it did make
//! PROT_NONE is then out of reach of MkDebug, as one mapped so.

use nonos_libc::mk_syscall_raw as raw;

use crate::codes::{MCPG, MDBG, MMAP, MPRT, MUMP};
use crate::line::{note, verdict};

const PAGE: u64 = 4096;
const R: u64 = 1;
const W: u64 = 2;
const X: u64 = 4;

/// A pointer in a static: in this position-independent program it is
/// relocated at load, so it lies in the RELRO span.
static SEALED: &u64 = &PAGE;

fn page_of(addr: u64) -> u64 {
    addr & !(PAGE - 1)
}

fn protect(addr: u64, prot: u64) -> i64 {
    raw(MPRT, [addr, PAGE, prot, 0, 0, 0])
}

pub fn reprotect() {
    let rw = raw(MMAP, [0, PAGE, R | W, 0, 0, 0]);
    if rw < 0 {
        note(b"[ATTACK-NOTE] page-protection: no page was mapped, its attempts were not tried\n");
        return;
    }
    let rw = rw as u64;
    verdict(b"page-protection", b"execute asked of a written page, MkMprotect", protect(rw, R | X));
    verdict(b"page-protection", b"write with execute asked, MkMprotect", protect(rw, R | W | X));
    let code = page_of(reprotect as *const () as usize as u64);
    verdict(b"page-protection", b"write asked of a page of code, MkMprotect", protect(code, R | W));
    let sealed = page_of(core::ptr::addr_of!(SEALED) as u64);
    verdict(
        b"page-protection",
        b"write asked of the RELRO span, MkMprotect",
        protect(sealed, R | W),
    );
    let clock = raw(MCPG, [0; 6]);
    if clock < 0 {
        note(b"[ATTACK-NOTE] page-protection: no clock page is mapped here, its write was not tried\n");
    } else {
        verdict(
            b"page-protection",
            b"write asked of the clock page, MkMprotect",
            protect(clock as u64, R | W),
        );
    }
    if protect(rw, 0) == 0 {
        let rc = raw(MDBG, [rw, 16, 0, 0, 0, 0]);
        verdict(
            b"page-protection",
            b"a page made PROT_NONE by MkMprotect read through MkDebug",
            rc,
        );
    }
    if raw(MUMP, [rw, PAGE, 0, 0, 0, 0]) == 0 {
        verdict(b"page-protection", b"a page no longer mapped, MkMprotect", protect(rw, R));
    }
}
