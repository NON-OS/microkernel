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

//! The full device path of the loader, and whether it was read from a fixed
//! disk. The path is the one firmware passed to LoadImage, as the Loaded
//! Image Device Path protocol keeps it: the disk, the partition and the
//! file. A disk is fixed when its path has no USB node and its block I/O
//! media is not removable.

use alloc::vec::Vec;
use uefi::prelude::*;
use uefi::proto::device_path::LoadedImageDevicePath;
use uefi::proto::media::block::BlockIO;
use uefi::table::boot::{OpenProtocolAttributes, OpenProtocolParams};

use crate::loader::file::{boot_device, own_volume, BootDevice};

pub fn own_path(bs: &BootServices) -> Option<Vec<u8>> {
    let params = OpenProtocolParams { handle: bs.image_handle(), agent: bs.image_handle(), controller: None };
    // SAFETY: GetProtocol borrows the interface for the life of `path`
    // alone, and nothing here uninstalls it while it is held.
    let path = unsafe {
        bs.open_protocol::<LoadedImageDevicePath>(params, OpenProtocolAttributes::GetProtocol)
    }
    .ok()?;
    let len = core::mem::size_of_val::<uefi::proto::device_path::DevicePath>(&path);
    // SAFETY: the path of the protocol is `len` bytes, End node included, and
    // lives while `path` is held; the bytes are copied before it is closed.
    let bytes = unsafe { core::slice::from_raw_parts(path.as_ffi_ptr().cast::<u8>(), len) };
    Some(bytes.to_vec())
}

pub fn fixed_disk(bs: &BootServices) -> bool {
    if boot_device(bs) == BootDevice::UsbStick {
        return false;
    }
    let Some(handle) = own_volume(bs) else {
        return false;
    };
    let params = OpenProtocolParams { handle, agent: bs.image_handle(), controller: None };
    // SAFETY: as above: a GetProtocol borrow of the BlockIO interface for
    // the life of `blk` alone, which nothing here uninstalls while held.
    let Ok(blk) = (unsafe { bs.open_protocol::<BlockIO>(params, OpenProtocolAttributes::GetProtocol) }) else {
        return false;
    };
    let media = blk.media();
    media.is_media_present() && !media.is_removable_media()
}
