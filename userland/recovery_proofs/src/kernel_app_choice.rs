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

//! The app bits and `profile.rs` of the kernel. The gate is a stand-in
//! that keeps, per test thread, the mask a profile withholds; the real
//! gate also masks it by the apps the build carries, which is a build
//! fact and not one of the profile.

#[path = "../../../src/userspace/init/app_choice/bits.rs"]
pub mod bits;
#[path = "../../../src/userspace/init/app_choice/profile.rs"]
pub mod profile;

pub mod gate {
    use std::cell::Cell;

    thread_local! {
        static OFF: Cell<u32> = const { Cell::new(0) };
    }

    pub fn withhold(mask: u32) {
        OFF.with(|o| o.set(o.get() | mask));
    }

    /// The mask withheld on this thread, cleared for the next boot.
    pub fn take() -> u32 {
        OFF.with(|o| o.replace(0))
    }
}

#[cfg(test)]
#[path = "tests/apps.rs"]
mod tests;
