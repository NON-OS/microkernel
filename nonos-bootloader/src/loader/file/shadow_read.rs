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

//! The floor shadow read from the disk this loader was read from, through the
//! firmware's block I/O: its GPT, then the key header's one sector. Read only;
//! a disk that cannot be read, or holds no key header, has no shadow.

use uefi::prelude::*;
use uefi::proto::media::block::BlockIO;
use uefi::table::boot::{OpenProtocolAttributes, OpenProtocolParams};
use uefi::Handle;

use super::floor_shadow::{key_lba, shadow};
use super::gpt_entry::{entries, ENTRY_BYTES_MAX};
use super::own_disk::ours;
use super::pages::{Pages, PAGE};
use super::read_retry::read_all;

/// The highest shadow on the loader's own disks; `None` when none holds one.
pub fn read_floor_shadow(bs: &BootServices) -> Option<u64> {
    let handles = bs.find_handles::<BlockIO>().ok()?;
    let own = ours(bs, &handles);
    handles.iter().zip(own).filter(|(_, own)| *own).filter_map(|(&h, _)| on_disk(bs, h)).max()
}

fn on_disk(bs: &BootServices, disk: Handle) -> Option<u64> {
    let params = OpenProtocolParams { handle: disk, agent: bs.image_handle(), controller: None };
    /* SAFETY: GetProtocol borrows the interface for the life of the scope
     * alone, and nothing here uninstalls it while it is held. */
    let blk = unsafe { bs.open_protocol::<BlockIO>(params, OpenProtocolAttributes::GetProtocol) }.ok()?;
    let media = blk.media();
    let block = media.block_size() as u64;
    if !media.is_media_present() || media.is_logical_partition() || block == 0 || PAGE as u64 % block != 0 {
        return None;
    }
    let head = Pages::new(bs, 1)?;
    let header = &mut head.bytes()[..block as usize];
    read_all(&blk, block, 1, header)?;
    let lba = match entries(header) {
        Some((first, count, size)) => {
            let table = Pages::new(bs, ENTRY_BYTES_MAX.div_ceil(PAGE))?;
            let len = (count * size).div_ceil(block as usize) * block as usize;
            let bytes = &mut table.bytes()[..len];
            read_all(&blk, block, first, bytes)?;
            key_lba(&bytes[..count * size], size)?
        }
        None => key_lba(&[], 0)?,
    };
    let sector = Pages::new(bs, 1)?;
    let bytes = &mut sector.bytes()[..block as usize];
    read_all(&blk, block, lba, bytes)?;
    shadow(bytes)
}
