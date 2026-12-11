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

//! One span of the address space of a guest, the fields of guest/region.rs
//! `Region` alone: that file also turns a span into the kernel page
//! protection, from constants the host has no copy of, and /proc reads
//! only the span. Every span lies in user space, below USER_MAX.

#[derive(Clone, Copy, Default)]
pub struct Region {
    pub at: u64,
    pub len: u64,
    pub write: bool,
    pub exec: bool,
    pub access: bool,
    pub unproven: bool,
    pub backed: bool,
    pub kept: bool,
}
