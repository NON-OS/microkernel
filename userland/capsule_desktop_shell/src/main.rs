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

mod apps_off;
mod bench;
mod bench_line;
mod compositor_client;
mod frametime;
mod heap_size;
mod input_router_client;
mod installer_client;
mod keep_client;
mod keyring_client;
mod power_off_client;
mod protocol;
mod render;
mod server;
mod setup;
mod sound;
mod state;
mod vfs_client;
mod wait_for_setup;
mod wallpaper_client;
mod wm_client;

use nonos_libc::{heap_init_from, heap_init_sized, mk_exit};

/// # Safety
/// The kernel enters here once, on the capsule's own fresh stack.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init_sized(heap_size::SHELL_HEAP).is_err() {
        // Refused its usual start, the shell asks for a smaller one rather
        // than end: an end is a restart, refused again, and a black screen.
        if heap_init_from(heap_size::SHORT_START, heap_size::SHELL_HEAP).is_err() {
            let _ = nonos_libc::slice::debug_held::debug_line_if_held(
                b"[SHELL] no memory for its heap: the desktop shell ends (exit 1)\n",
            );
            mk_exit(1);
        }
    }
    bench::began();
    let ctx = wait_for_setup::wait_for_setup();
    server::run(ctx);
}
