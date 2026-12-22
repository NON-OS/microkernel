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
use store::budget_size::{first_heap, for_ram, set, DATA_BYTES_MAX};

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    /*
     * The heap holds the clients' budget, sized to the machine, and the
     * staged packages and the server beside it. MkMmap backs every page it
     * maps, so only the floor is bound before vfs serves; the rest of the
     * budget is grown to between requests (server/grow.rs).
     */
    let wanted = ram::total().map_or(DATA_BYTES_MAX, for_ram);
    // Memory short as vfs starts takes a smaller first budget, never a
    // restart that meets the same shortage; growth catches up as it frees.
    let Some(budget) = first_heap(|bytes| heap_init_sized(bytes).is_ok()) else {
        start_note::no_heap();
        mk_exit(1);
    };
    if budget < DATA_BYTES_MAX {
        set(budget);
        start_note::smaller(budget);
    }
    server::run(wanted);
}
