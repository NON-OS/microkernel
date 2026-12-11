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

//! capsule_records: the platform-records probe (docs/platform/records.md).
//! Started once at boot on the `records` profile, it takes the loopback,
//! virtio-net and storage figures, prints one `[RECORD]` line for each on
//! the serial line, then `[RECORD] done`, and exits. It serves nothing on
//! its port. tools/nonos-records boots the image and reads the lines.

#![no_std]
#![no_main]

extern crate alloc;

mod disk;
mod io;
mod loopback;
mod reader;
mod run;
mod sock;
mod stats;
mod virtio;

use nonos_libc::{heap_init, mk_exit};

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    mk_exit(run::run());
}
