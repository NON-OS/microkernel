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

//! Where a write to the kept disk may land, the kernel files mounted by path:
//! Kani proves the rule for every input, the tests walk its edges.

#[path = "../../../../src/hardware/block_device/tools_write.rs"]
mod tools_write;
#[path = "../../../../src/hardware/block_device/write_window.rs"]
mod write_window;

#[cfg(kani)]
mod kani;
#[cfg(test)]
mod tests;
