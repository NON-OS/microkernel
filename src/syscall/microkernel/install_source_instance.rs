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

//! Which service a disk in use is served by, as the installer lists it.

/// The instance of `driver.virtio_blkN` for the row key `key` the block
/// layer gives a virtio-blk disk: N is the key. None for a key no service
/// is named for. AHCI, NVMe and USB storage each run one service, instance 0.
pub(crate) const fn virtio_instance(key: u32) -> Option<u8> {
    if key > u8::MAX as u32 {
        return None;
    }
    Some(key as u8)
}
