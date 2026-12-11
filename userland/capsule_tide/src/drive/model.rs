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
//! The parts of a model on the signed models drive (nonos_pkg_drive, role 2):
//! each part found by the SHA-256 the catalogue pins for it and held to the
//! the length of the catalogue, then read straight into the buffer of the wave with every
//! chunk checked against the digest tree of the drive before a byte is used.
//! The header is the block the kernel verified when it kept the drive: the
//! kernel answers reads of the sectors of the header from that copy.

use alloc::vec;
use alloc::vec::Vec;

use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::reader::{Drive, Sectors, Span};
use nonos_pkg_drive::{Error, Header};

/// The most one read returns, as the reads of the volume.
const MOST: usize = 4 << 20;

pub struct ModelDrive<S: Sectors> {
    drive: Drive<S>,
    /// The bytes of each part on the drive, in the order of the model.
    spans: Vec<Span>,
}

/// The kept header block, read a call worth of sectors at a time.
fn header<S: Sectors>(dev: &S) -> Result<Vec<u8>, Error> {
    let mut block = vec![0u8; HEADER_BYTES];
    let step = S::MAX_BYTES - S::MAX_BYTES % 512;
    for (i, piece) in block.chunks_mut(step).enumerate() {
        dev.read((i * step / 512) as u64, piece)?;
    }
    Ok(block)
}

impl<S: Sectors> ModelDrive<S> {
    /// The drive on `dev` when it holds every part `pinned` names, each as
    /// (bytes, sha256); None when it lacks one or holds one at another
    /// length. Err when the drive cannot be read or fails its checks.
    pub fn find(dev: S, pinned: &[(u64, [u8; 32])]) -> Result<Option<Self>, Error> {
        let block = header(&dev)?;
        // The kernel kept the drive only once the image fit its disk, and it
        // bounds every read to the disk: the length of the header is the
        // capacity a reader needs.
        let capacity = Header::parse(&block)?.image_bytes;
        let drive = Drive::from_kept_header(dev, capacity, &block, 0)?;
        let spans: Option<Vec<Span>> = pinned
            .iter()
            .map(|(bytes, sha)| drive.model(sha).filter(|s| s.size == *bytes))
            .collect();
        Ok(spans.map(|spans| ModelDrive { drive, spans }))
    }

    /// Up to `out.len()` bytes of part `part` from `offset`, at most 4 MiB,
    /// every chunk checked; 0 at the end of the part.
    pub fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, Error> {
        let span = *self.spans.get(part).ok_or(Error::Range)?;
        let n = out.len().min(MOST);
        self.drive.stream_at(span, offset, &mut out[..n])
    }
}
