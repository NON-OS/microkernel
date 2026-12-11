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

//! The boot id and the fresh uuid /proc/sys/kernel/random gives (made/
//! boot_id.rs double): fixed, since the shipped one draws them from the
//! the random source of kernel. Each is a version 4, variant 1 uuid, as there.

use alloc::vec::Vec;

pub fn boot_id() -> Vec<u8> {
    b"6e6f6e6f-0000-4000-8000-000000000001".to_vec()
}

pub fn uuid() -> Vec<u8> {
    b"6e6f6e6f-0000-4000-8000-000000000002".to_vec()
}
