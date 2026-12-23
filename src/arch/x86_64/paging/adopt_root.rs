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

//! `adopt_root`: load a new root and drop every translation of this CPU,
//! global ones included, for a root that maps the same memory in new
//! tables (memory/paging/table_takeover.rs).

/// CR4.PGE.
const PGE: u64 = 1 << 7;

/// Load `cr3`, then clear CR4.PGE and put it back, which drops global
/// translations too.
///
/// # Safety
/// Ring 0, interrupts off, and the tables `cr3` names map RIP, RSP and
/// every address in use as the running ones do.
pub unsafe fn adopt_root(cr3: u64) {
    // SAFETY: the contract; CR4 is written back with its own value, and
    // with PGE clear in between, which every CPU accepts.
    unsafe {
        core::arch::asm!(
            "mov cr3, {r}",
            "mov {c}, cr4",
            "mov {t}, {c}",
            "and {t}, {m}",
            "mov cr4, {t}",
            "mov cr4, {c}",
            r = in(reg) cr3,
            m = in(reg) !PGE,
            c = out(reg) _,
            t = out(reg) _,
            options(nostack, preserves_flags)
        )
    };
}
