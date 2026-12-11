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

//! Host tests for the meter (capsule_payment). The modules under `handlers`
//! and `server`, `keccak` and `wipe` are the real files from capsule_payment,
//! mounted by #[path] under the crate paths they are written against, so the
//! tests check shipping code rather than a copy. The modules those files
//! reach that ask the kernel answer from `stand_ins` on the host.
//!
//! The capsule itself is a no_std binary for x86_64-nonos-user whose libc
//! carries the panic handler and the allocator, so it has no host test build
//! of its own; this crate is its host lane.

#![cfg(test)]

// The capsule sources reach the heap through `alloc`; declaring it lets them
// compile unchanged against the host std.
extern crate alloc;

mod handlers;
#[path = "../../capsule_payment/src/keccak.rs"]
mod keccak;
mod server;
mod stand_ins;
#[path = "../../capsule_payment/src/wipe.rs"]
mod wipe;

// At the crate root, where the mounted files look for them.
use stand_ins::{jobs, keys, meter, orders};

mod fixtures;
mod helper_tests;
mod order_new_tests;
mod order_status_tests;
