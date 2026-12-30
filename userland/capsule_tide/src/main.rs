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
//! engine.tide: the Tide engine answering the engine ABI on its service
//! port, with the models of the signed set read off the data volume.

#![no_std]
#![no_main]

extern crate alloc;

mod direct;
mod drive;
mod fitted;
#[cfg(feature = "gate")]
mod gate;
#[cfg(feature = "gate")]
mod gate_call;
#[cfg(feature = "gate")]
mod gate_class;
#[cfg(feature = "gate")]
mod gate_class_timed;
#[cfg(feature = "gate")]
mod gate_copy;
#[cfg(feature = "gate")]
mod gate_draft;
#[cfg(feature = "gate")]
mod gate_fit;
#[cfg(feature = "gate")]
mod gate_fork;
#[cfg(feature = "gate")]
mod gate_memo;
#[cfg(feature = "gate")]
mod gate_r4;
#[cfg(feature = "gate")]
mod gate_replay;
#[cfg(feature = "gate")]
mod gate_run;
#[cfg(feature = "gate")]
mod gate_speed;
#[cfg(feature = "gate")]
mod gate_steps;
#[cfg(feature = "gate")]
mod gate_stock;
#[cfg(feature = "gate")]
mod gate_timed;
#[cfg(feature = "gate")]
mod gate_timed_spec;
#[cfg(feature = "gate")]
mod gate_train;
mod heap_back;
mod heap_steps;
mod host;
#[cfg(target_arch = "aarch64")]
mod hwcap_words;
mod hwcaps;
mod memory;
mod night;
mod on_disk;
mod reading;
mod server;
#[cfg(feature = "gate")]
mod shares;
mod sizing;
mod stats;
mod text;
mod vault;
mod volume;
mod workers;

use nonos_libc::mk_exit;

/// The entry of the process.
///
/// # Safety
///
/// The kernel calls it once, on the fresh stack of the process.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    // The classes the start header shows of the kernel, before any table is read.
    hwcaps::declare();
    match memory::init() {
        // Backed once the disk says which class it carries.
        Some(sized) => server::run(memory::back(on_disk::settle(sized))),
        None => mk_exit(1),
    }
}
