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

//! How much room an Apple core gives the stage and its kernel to execute in.
//! From the M4 on iBoot takes the range from the executable segment of the
//! Mach-O the installer writes, which starts with the stage
//! (tools/nonos-install-mac/src/macho.rs), so its size is chosen here for
//! the writer and for the check of what goes in it.

/// Bytes from the start of the stage to the end of the range: a 16 MiB slot,
/// 2 MiB of alignment less a page, and 176 MiB. The desktop kernel spans
/// 170 MiB, its bootstrap heap and stacks included.
pub const EXEC_WINDOW: u64 = (16 << 20) + ((2 << 20) - 0x4000) + (176 << 20);
