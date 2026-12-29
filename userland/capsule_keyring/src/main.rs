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

mod allowance;
mod backup;
#[cfg(feature = "dev-publish")]
mod devkey;
mod entropy;
mod gitcred;
mod home;
mod lock;
mod protocol;
mod roots;
mod server;
mod store;
mod vault;
mod wipe;

use nonos_libc::{heap_init, heap_init_sized, mk_exit};

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    // Room for the Argon2id work areas of the lock verifier and of a backup;
    // without it the keyring still serves, and those answer E_NOMEM.
    if heap_init_sized(backup::HEAP_WITH_BACKUP).is_err() && heap_init().is_err() {
        mk_exit(1);
    }
    server::run();
}
