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

//! nox_probe: a development image check that capsule_nox_settle reads the
//! NOX set on the local chain (chain 31337, the `--dev-chain` lane). It
//! waits for nox_settle to answer HEALTHCHECK, then asks one READ of each
//! contract of the view table. nox_settle answers a READ only after the
//! runtime of the contract matched the pin of nonos_nox_config, so an
//! answer is a pin held on the chain the image reached. One serial line
//! per contract and a total, then it exits. Development images alone carry
//! it (CAPSULE_DEV_ONLY).

#![no_std]
#![no_main]

extern crate alloc;

#[cfg(feature = "devnet")]
mod call;
mod io;
#[cfg(feature = "devnet")]
mod plan;
#[cfg(feature = "devnet")]
mod run;

use nonos_libc::{heap_init, mk_exit};

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    mk_exit(start());
}

#[cfg(feature = "devnet")]
fn start() -> i32 {
    run::run()
}

// The release build of a development capsule: with no local chain known,
// there is nothing to read.
#[cfg(not(feature = "devnet"))]
fn start() -> i32 {
    io::say("done: built without the local test chain");
    2
}
