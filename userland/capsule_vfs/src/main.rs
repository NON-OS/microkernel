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

#![no_std]
#![no_main]

extern crate alloc;

mod blk;
mod bundles;
mod pkg;
mod protocol;
mod ram;
mod server;
mod start_note;
mod store;

use nonos_libc::{heap_init_sized, mk_exit};
use store::budget_size::{first_heap, for_ram, set, step_for_ram, DATA_BYTES_MAX};

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    /*
     * The heap holds the clients' budget, sized to the machine, and the
     * staged packages and the server beside it. Its cap is that whole size
     * and only its floor is mapped now: pages are backed as they are used
     * (store/fdtable/budget_size.rs).
     */
    let total = ram::total();
    let wanted = total.map_or(DATA_BYTES_MAX, for_ram);
    // A heap not made even at its floor takes a smaller budget, never a
    // restart that meets the same shortage.
    let Some(budget) = first_heap(wanted, |bytes| heap_init_sized(bytes).is_ok()) else {
        start_note::no_heap();
        mk_exit(1);
    };
    set(budget);
    if budget < DATA_BYTES_MAX {
        start_note::smaller(budget);
    }
    // Each growth sized to the machine, so a small one keeps its memory for
    // the programs a person opens (budget_size.rs step_for_ram).
    nonos_libc::heap_step_max(total.map_or(64 << 20, step_for_ram));
    server::run();
}
