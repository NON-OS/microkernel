// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! `BlockFsNode`: an inode generation, mode, ownership, link count, size,
//! block count, timestamps, first record LBA and digest.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockFsNode {
    pub generation: u64,
    pub mode: u16,
    pub uid: u32,
    pub gid: u32,
    pub links: u32,
    pub size: u64,
    pub blocks: u64,
    pub ctime: u64,
    pub mtime: u64,
    pub atime: u64,
    pub first_record_lba: u64,
    pub digest: [u8; 32],
}
