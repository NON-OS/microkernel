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
//! The files of a model checked block by block, whatever reads them in
//! (docs/kernel/tide-direct-read.md): read whole once at open, each file
//! must hash to the SHA-256 of its catalogue, and the BLAKE3 of each block is kept.
//! Every later read covers whole blocks and checks each against its digest
//! before a byte of it is used: the disk is not trusted between reads, and
//! a changed byte fails the read. capsule_tide_proofs::direct_checked runs
//! it over a file in memory.

use super::blocks::{block_span, blocks, cover, run_span, BLOCK};
use alloc::vec::Vec;
use nonos_hash::Sha256;

/// Why a direct read did not give the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fail {
    /// The kernel refused the read: its errno. The copying path still reads.
    Refused(i64),
    /// A block is not the one verified at open, or a whole file was not its
    //those of / catalogue.
    Changed,
}

struct File {
    bytes: u64,
    digests: Vec<[u8; 32]>,
}

/// Where the blocks come from: the read surface the drive writes, or on
/// the host a file in memory.
pub trait Source {
    /// `len` bytes of the `bytes`-long file from `at` into the buffer; the
    /// errno of a refusal.
    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), i64>;
    /// The first `n` bytes of the buffer as the last fill left them.
    fn view(&mut self, n: usize) -> &[u8];
}

pub struct Checked<S> {
    source: S,
    files: Vec<File>,
}

impl<S: Source> Checked<S> {
    /// Every file of a model read whole from `source` and checked against
    /// its pinned SHA-256, each as (bytes, sha256), its block digests kept.
    pub fn open(source: S, files: &[(u64, [u8; 32])]) -> Result<Checked<S>, Fail> {
        let mut d = Checked { source, files: Vec::new() };
        for &(bytes, sha256) in files {
            let file = d.verify(bytes, &sha256)?;
            d.files.push(file);
        }
        Ok(d)
    }

    fn verify(&mut self, bytes: u64, sha256: &[u8; 32]) -> Result<File, Fail> {
        let (mut whole, mut digests) = (Sha256::new(), Vec::new());
        let mut first = 0;
        while first < blocks(bytes) {
            let (_, count) = cover(first * BLOCK, u64::MAX, bytes).ok_or(Fail::Changed)?;
            let (at, len) = run_span(first, count, bytes);
            self.fill(bytes, at, len)?;
            let run = self.source.view(len as usize);
            whole.update(run);
            for i in 0..count {
                let (b_at, b_len) = block_span(first + i, bytes);
                let from = (b_at - at) as usize;
                digests.push(*blake3::hash(&run[from..from + b_len as usize]).as_bytes());
            }
            first += count;
        }
        if &whole.finalize() != sha256 {
            return Err(Fail::Changed);
        }
        Ok(File { bytes, digests })
    }

    /// Up to `out.len()` bytes of file `part` from `offset`, each block they
    /// come from checked; 0 at the end of the file.
    pub fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, Fail> {
        let bytes = self.files.get(part).map(|f| f.bytes).ok_or(Fail::Refused(-22))?;
        let Some((first, count)) = cover(offset, out.len() as u64, bytes) else { return Ok(0) };
        let (at, len) = run_span(first, count, bytes);
        self.fill(bytes, at, len)?;
        let file = &self.files[part];
        let run = self.source.view(len as usize);
        for i in 0..count {
            let (b_at, b_len) = block_span(first + i, bytes);
            let from = (b_at - at) as usize;
            let want = file.digests.get((first + i) as usize).ok_or(Fail::Changed)?;
            if blake3::hash(&run[from..from + b_len as usize]).as_bytes() != want {
                return Err(Fail::Changed);
            }
        }
        let skip = (offset - at) as usize;
        let n = out.len().min(len as usize - skip);
        out[..n].copy_from_slice(&run[skip..skip + n]);
        Ok(n)
    }

    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), Fail> {
        self.source.fill(bytes, at, len).map_err(Fail::Refused)
    }
}
