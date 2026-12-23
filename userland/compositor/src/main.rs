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

mod display;
mod frame_pacer;
mod protocol;
mod refusal_note;
mod requests;
mod say;
mod server;
mod setup;
mod state;
mod sw_blitter;
mod wait_for_setup;
mod waiting_line;

use nonos_libc::{heap_init, mk_exit, slice::service::service_register};

const SERVICE_NAME: &[u8] = b"compositor";
const SERVICE_PORT: u32 = 4310;

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        let _ = nonos_libc::slice::bytes::debug_line(
            b"[COMPOSITOR] no memory for its heap: nothing can be drawn (exit 1)\n",
        );
        mk_exit(1);
    }
    let ctx = wait_for_setup::wait_for_setup();
    if service_register(SERVICE_NAME, SERVICE_PORT) < 0 {
        mk_exit(1);
    }
    server::run(ctx);
}
