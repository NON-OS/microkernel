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

//! The link of a finished stream, mounted.

use super::error::VolumeError;
use crate::fs::blockfs::{BlockFsMount, FileStream};

#[path = "../../../../../../src/fs/blockfs_volume/import_feed/link.rs"]
mod link;
#[path = "../../../../../../src/fs/blockfs_volume/import_feed/reread.rs"]
mod reread;

/// `stream` linked under `name` as the end of a fed import links it.
pub fn link_stream(
    key: &[u8; 32],
    mount: &mut BlockFsMount,
    name: &[u8],
    stream: Box<FileStream>,
    want: &[u8; 32],
) -> Result<(), VolumeError> {
    link::link(key, mount, name, stream, want)
}
