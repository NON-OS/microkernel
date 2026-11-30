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

//! net.raw's arguments, the lab it serves (spawn.rs).

/// The lab it serves, as the kernel was built with it: net.raw's arguments.
/// Only a lab kernel has one, and only a lab kernel builds net.raw in.
#[cfg(feature = "nonos-capsule-net-raw")]
pub(super) fn lab() -> alloc::vec::Vec<alloc::string::String> {
    alloc::vec![
        alloc::string::String::from(crate::hardware::broker::lab_nic::LAB_ADDR),
        alloc::string::String::from(crate::hardware::broker::lab_nic::LAB_NETS),
    ]
}
#[cfg(not(feature = "nonos-capsule-net-raw"))]
pub(super) fn lab() -> alloc::vec::Vec<alloc::string::String> {
    alloc::vec::Vec::new()
}
