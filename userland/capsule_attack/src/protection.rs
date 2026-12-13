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

//! Pages of this capsule the kernel keeps it out of. A page mapped
//! PROT_NONE holds a frame the program may not touch, so the kernel copies
//! nothing out of it for MkDebug either (`src/syscall/microkernel/memory/perms.rs`).

use nonos_libc::mk_syscall_raw as raw;

use crate::codes::{MDBG, MMAP};
use crate::line::{note, verdict};

const PAGE: u64 = 4096;

pub fn page_protection() {
    let none = raw(MMAP, [0, PAGE, 0, 0, 0, 0]);
    if none < 0 {
        note(b"[ATTACK-NOTE] page-protection: no PROT_NONE page was mapped, its read was not tried\n");
        return;
    }
    let rc = raw(MDBG, [none as u64, 16, 0, 0, 0, 0]);
    verdict(b"page-protection", b"a page mapped PROT_NONE read through MkDebug", rc);
}
