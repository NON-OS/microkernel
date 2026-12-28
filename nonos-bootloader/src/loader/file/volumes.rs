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

//! The root of every file system the firmware gives, each opened once a
//! boot and kept, for every file the loader reads.
//!
//! The volumes are opened with GET_PROTOCOL: a borrow of the interface that
//! leaves the drivers holding it alone. An EXCLUSIVE open makes the
//! firmware stop each driver that holds the protocol BY_DRIVER before it
//! returns (UEFI OpenProtocol), on every volume and for every file, and no
//! read here needs a volume to itself. The handles are asked again on each
//! search, as a volume can come up between searches; only a volume not
//! opened yet is opened. The loader volume is asked first (own_volume.rs).
//! A root kept for the boot goes stale when a stick is changed in the menu
//! or the firmware reports its media changed: an answer that says so drops
//! the root, the volume is opened once more and asked again
//! (volume_rule.rs), so a stick put back is read before the next start.

extern crate alloc;

use alloc::vec::Vec;
use spin::Mutex;
use uefi::prelude::*;
use uefi::proto::media::file::Directory;
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::table::boot::{OpenProtocolAttributes, OpenProtocolParams};
use uefi::Handle;

use super::own_volume::own_first;
use super::types::{FileLoadError, FileResult};
use super::volume_rule::stale;

struct Roots(Vec<(Handle, Directory)>);

// SAFETY: boot services run on the boot processor alone, before
// ExitBootServices; no other thread ever holds a root, and the loader reads
// no file after it.
unsafe impl Send for Roots {}

static ROOTS: Mutex<Roots> = Mutex::new(Roots(Vec::new()));

/// The first answer `ask` gives of a volume root, the loader volume first;
/// `Ok(None)` when no volume gives one, `NoFilesystem` when the firmware
/// gives no file system at all. A root whose answer says it went stale is
/// dropped and its volume opened and asked once more; `ask` is told which
/// answer is the last its volume gives.
pub fn first_root<R>(
    bs: &BootServices,
    mut ask: impl FnMut(&mut Directory, bool) -> uefi::Result<R>,
) -> FileResult<Option<R>> {
    let handles = bs.find_handles::<SimpleFileSystem>().map_err(|_| FileLoadError::NoFilesystem)?;
    if handles.is_empty() {
        return Err(FileLoadError::NoFilesystem);
    }
    let mut roots = ROOTS.lock();
    for handle in own_first(bs, &handles) {
        for fresh in [false, true] {
            if !roots.0.iter().any(|(h, _)| *h == handle) {
                let Some(root) = open_root(bs, handle) else { break };
                roots.0.push((handle, root));
            }
            let Some(at) = roots.0.iter().position(|(h, _)| *h == handle) else { break };
            match ask(&mut roots.0[at].1, fresh) {
                Ok(found) => return Ok(Some(found)),
                Err(e) if stale(e.status().0) => {
                    roots.0.swap_remove(at);
                    if fresh {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    }
    Ok(None)
}

/// The root of the volume on `handle`, opened by a GET_PROTOCOL borrow.
pub fn open_root(bs: &BootServices, handle: Handle) -> Option<Directory> {
    let params = OpenProtocolParams { handle, agent: bs.image_handle(), controller: None };
    // SAFETY: a GET_PROTOCOL borrow of the file system for the life of `fs`
    // alone, which nothing here uninstalls while it is held; the root it
    // opens is a file handle of its own and outlives the borrow.
    let mut fs = unsafe {
        bs.open_protocol::<SimpleFileSystem>(params, OpenProtocolAttributes::GetProtocol)
    }
    .ok()?;
    fs.open_volume().ok()
}
