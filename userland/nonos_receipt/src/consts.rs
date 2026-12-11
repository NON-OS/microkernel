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
//! The fixed numbers of NRC v1 (abi/receipt_chain.toml).

pub const MAGIC: &[u8; 8] = b"NONOSRCP";
pub const VERSION: u16 = 1;
pub const LINK_COUNT: u16 = 7;
pub const HEADER_LEN: usize = 16;
pub const LINK_HEAD_LEN: usize = 8;
pub const ATTACHMENT_HEAD_LEN: usize = 8;

pub const MAX_TEXT: usize = 1024;
pub const MAX_BODY: usize = 1 << 20;
pub const MAX_CERT: usize = 4096;
pub const MAX_SEALS: usize = 256;
pub const MAX_INFERENCES: usize = 1024;

pub const GENESIS_DOMAIN: &[u8] = b"NONOS.receipt.genesis.v1";
pub const LINK_DOMAIN: &[u8] = b"NONOS.receipt.link.v1";
pub const RECIPE_DOMAIN: &[u8] = b"NONOS.receipt.recipe.v1";
/// The chain head, the challenge link the document of 7 is made with, is L6.
pub const HEAD_AFTER: usize = 6;
