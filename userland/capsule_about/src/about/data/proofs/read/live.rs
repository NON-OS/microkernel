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

//! The proof bytes of this boot, as the kernel serves them to an installer
//! (`MkInstallSource`): the whole `kernel.bin`, cut here by its footer, and
//! the loader image beside its trailer. The kernel serves them only to a
//! holder of DeviceEnum. This window's mask (`own_caps::MASK`) does not
//! hold it, so the answer today is `Missing::Authority`, said before any
//! call is made.

use alloc::vec;
use alloc::vec::Vec;

use nonos_boot_check::image::{cut, measure};
use nonos_boot_check::Slot;
use nonos_libc::{
    mk_install_source, mk_install_source_size, INSTALL_SOURCE_BOOT_TRAILER,
    INSTALL_SOURCE_KERNEL_IMAGE, INSTALL_SOURCE_LOADER_IMAGE,
};

use crate::about::data::caps::DEVICE_ENUM;
use crate::about::data::own_caps::MASK;
use crate::about::data::proofs::judge::facts::{Facts, Loader};
use crate::about::data::proofs::live::{Inputs, Missing};

/// An image is read whole; none the kernel serves is near this.
const MOST: u64 = 64 << 20;
const CHUNK: usize = 64 << 10;

fn served(kind: u64, slot: Slot) -> Result<Vec<u8>, Missing> {
    let size = mk_install_source_size(kind).filter(|&n| n > 0 && n <= MOST);
    let size = size.ok_or(Missing::Served(slot, -1))? as usize;
    let mut out = vec![0u8; size];
    let mut at = 0;
    while at < size {
        let end = (at + CHUNK).min(size);
        match mk_install_source(kind, at as u64, &mut out[at..end]) {
            n if n > 0 => at += n as usize,
            n => return Err(Missing::Served(slot, n)),
        }
    }
    Ok(out)
}

pub fn live_inputs(f: &Facts) -> Result<Vec<Inputs>, Missing> {
    if MASK & DEVICE_ENUM == 0 {
        return Err(Missing::Authority);
    }
    let root = f.trees.and_then(|t| t.kernel).map(|t| t.root);
    let root = root.ok_or(Missing::NoRoot(Slot::Kernel))?;
    let image = served(INSTALL_SOURCE_KERNEL_IMAGE, Slot::Kernel)?;
    let trailer = cut(&image).ok_or(Missing::NoTrailer(Slot::Kernel))?.trailer.to_vec();
    let measurement = measure(Slot::Kernel, &image).ok_or(Missing::NoTrailer(Slot::Kernel))?;
    let mut all = vec![Inputs { slot: Slot::Kernel, root, measurement, trailer }];
    if let Some(Loader::Measured { tree, .. }) = f.loader {
        let pe = served(INSTALL_SOURCE_LOADER_IMAGE, Slot::Loader)?;
        let trailer = served(INSTALL_SOURCE_BOOT_TRAILER, Slot::Loader)?;
        let measurement = measure(Slot::Loader, &pe).ok_or(Missing::NoTrailer(Slot::Loader))?;
        all.push(Inputs { slot: Slot::Loader, root: tree.root, measurement, trailer });
    }
    Ok(all)
}
