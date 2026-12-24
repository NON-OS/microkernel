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

//! Entry point of the Linux box capsule: capsule_linux's tree, built with
//! the box-only rule (`linux/box_only.rs`), so every run names its box first.

#![no_std]
#![no_main]

extern crate alloc;

#[path = "../../capsule_linux/src/linux/mod.rs"]
mod linux;

/// # Safety
/// The kernel enters here once, on a fresh stack, before anything else in
/// this capsule has run.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    linux::run()
}
