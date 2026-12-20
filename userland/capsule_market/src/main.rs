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
/* No outside input may index, overflow or truncate: the market
 * is held to the lints its proto crate is. */
#![deny(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

extern crate alloc;

mod baseline;
mod bonds;
mod boot_index;
mod bootstrap_trust;
mod chain_hosts;
mod clock;
mod follow;
mod ingest;
mod install_ready;
mod local_keep;
mod logos;
mod protocol;
mod reviews;
mod server;
mod store;
mod verify;
mod work;

use nonos_libc::{heap_init, mk_exit};

use crate::store::Store;

#[cfg(not(feature = "offline-verify"))]
use crate::verify::CryptoVerifier as DefaultVerifier;

#[cfg(feature = "offline-verify")]
use crate::verify::RejectAll as DefaultVerifier;

/// The entry point of the capsule.
///
/// # Safety
///
/// Only the kernel calls it, once, on a fresh stack; nothing else may.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }

    let mut store = Store::empty();
    let verifier = DefaultVerifier;

    // Before the first query arrives, so a client never sees an empty
    // catalogue on a machine that has one.
    boot_index::load(&mut store, &verifier);
    // What earlier boots kept, now if vfs has read its store, else later.
    let restored = local_keep::restore(&mut store, &verifier);

    server::run(&mut store, &verifier, restored);
}
