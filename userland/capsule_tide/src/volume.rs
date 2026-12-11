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
//! Model files on the data volume, by the names the model set gives them,
//! read a part at an offset, at most 4 MiB a call: by the drive straight
//! into the read surface where the disk can be lent to (`direct`), else
//! through the volume.

use crate::direct::{Direct, Fail};
use crate::drive::{refused, Kernel, ModelDrive};
use crate::stats::note;
pub use crate::text::volume_name as name;
use alloc::boxed::Box;
use alloc::vec::Vec;
use nonos_libc::{mk_data_import, mk_data_read};
use nonos_pkg_drive::Error;
use tide_engine::tide::{IoError, PartRead};

/// The most one read returns.
const MOST: usize = 4 << 20;

pub struct Volume {
    pub names: Vec<Vec<u8>>,
    /// Each file (bytes, sha256), as the catalogue pins it.
    pub pinned: Vec<(u64, [u8; 32])>,
    /// Whether the kernel has imported each file onto the volume: only
    /// needed once a file is read through the volume.
    pub imported: Vec<bool>,
    /// The direct reads, while the kernel grants them; gone after the first
    /// refusal, which is said once.
    pub direct: Option<Direct>,
    /// The signed models drive, when it holds every part: read first, and
    /// gone after the first refusal of the kernel, which is said once.
    pub drive: Option<Box<ModelDrive<Kernel>>>,
}

/// The file as the signed set pins it: imported from the disk plan on its
/// first use, held to `sha256` and `bytes` by the kernel, which answers
/// later asks from the record it sealed beside the file. A file of the
/// name that the kernel did not import at this digest is refused: its
/// size alone says nothing, as anything that writes the volume could have
/// put it there. The file length, or the errno of the kernel.
pub fn verified(name: &[u8], sha256: &[u8; 32], bytes: u64) -> Result<u64, i32> {
    let done = mk_data_import(name, sha256, bytes);
    match u64::try_from(done) {
        Ok(n) if n == bytes => Ok(n),
        Ok(_) => Err(tide_abi::errno::EIO),
        Err(_) => Err(i32::try_from(done).unwrap_or(tide_abi::errno::EIO)),
    }
}

impl PartRead for Volume {
    fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, IoError> {
        if let Some(d) = self.drive.as_mut() {
            match d.read(part, offset, out) {
                Ok(n) => return Ok(n),
                // A chunk not the one the tree names of the drive: the wave fails.
                Err(Error::Digest) => return Err(IoError::Device),
                Err(_) => {
                    let errno = refused();
                    note(
                        alloc::format!(
                            "[TIDE] models drive reads stopped, errno {errno}: reading through the volume\n"
                        )
                        .as_bytes(),
                    );
                    self.drive = None;
                }
            }
        }
        if let Some(d) = self.direct.as_mut() {
            match d.read(part, offset, out) {
                Ok(n) => return Ok(n),
                // A block not the one verified: the wave that needed it fails.
                Err(Fail::Changed) => return Err(IoError::Device),
                Err(Fail::Refused(e)) => {
                    note(
                        alloc::format!(
                            "[TIDE] direct reads stopped, errno {e}: reading through the volume\n"
                        )
                        .as_bytes(),
                    );
                    self.direct = None;
                }
            }
        }
        let name = self.names.get(part).ok_or(IoError::Range)?;
        if !self.imported.get(part).copied().unwrap_or(false) {
            let &(bytes, sha256) = self.pinned.get(part).ok_or(IoError::Range)?;
            verified(name, &sha256, bytes).map_err(|_| IoError::Device)?;
            self.imported[part] = true;
        }
        let n = out.len().min(MOST);
        usize::try_from(mk_data_read(name, offset, &mut out[..n])).map_err(|_| IoError::Device)
    }
}
