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

//! FDT v17 structure-block token ids, the header magic and the version
//! bounds the parser accepts.

// FDT v17 token IDs. All tokens are 4-byte aligned within the
// structure block.
pub const FDT_BEGIN_NODE: u32 = 0x0000_0001;
pub const FDT_END_NODE: u32 = 0x0000_0002;
pub const FDT_PROP: u32 = 0x0000_0003;
pub const FDT_NOP: u32 = 0x0000_0004;
pub const FDT_END: u32 = 0x0000_0009;

pub const FDT_MAGIC: u32 = 0xD00D_FEED;

// Oldest version we read: the first with `size_dt_struct` in the header.
pub const FDT_FIRST_VERSION: u32 = 17;

// Last compatible version we accept. Common boot DTBs ship v17.
pub const FDT_LAST_COMP_VERSION: u32 = 16;
