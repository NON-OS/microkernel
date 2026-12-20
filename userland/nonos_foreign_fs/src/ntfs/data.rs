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

//! The bytes of a stream: resident in its record, or along its run list.
//! A sparse run, and every byte past the initialized length, reads as zero.
//! A compressed or encrypted stream is refused: its bytes on the disk are
//! not its contents.

use alloc::vec::Vec;

use super::attr::{Attr, Body};
use super::runs::{decode, Run};
use super::volume::Ntfs;
use crate::{FsError, Sectors};

const COMPRESSED: u16 = 0x00FF;
const ENCRYPTED: u16 = 0x4000;

/// The runs of a non-resident stream.
pub(super) fn runs_of<S: Sectors>(v: &Ntfs<S>, a: &Attr) -> Result<Vec<Run>, FsError> {
    match a.body {
        Body::NonResident { first_vcn, runs, .. } => decode(runs, first_vcn, v.geo.clusters),
        Body::Resident(_) => Ok(Vec::new()),
    }
}

pub(super) fn size(a: &Attr) -> u64 {
    match a.body {
        Body::Resident(b) => b.len() as u64,
        Body::NonResident { size, .. } => size,
    }
}

/// `out.len()` bytes of the stream from `offset`, all inside it.
pub(super) fn read_runs<S: Sectors>(
    v: &mut Ntfs<S>,
    runs: &[Run],
    init: u64,
    offset: u64,
    out: &mut [u8],
) -> Result<(), FsError> {
    let cb = v.geo.cluster_bytes as u64;
    let mut done = 0;
    while done < out.len() {
        let at = offset + done as u64;
        let left = out.len() - done;
        if at >= init {
            out[done..].fill(0);
            return Ok(());
        }
        let (vcn, within) = (at / cb, at % cb);
        let run = runs.iter().find(|r| r.vcn <= vcn && vcn < r.vcn + r.len);
        let run = run.ok_or(FsError::Corrupt("stream shorter than its size"))?;
        let span = (run.vcn + run.len - vcn) * cb - within;
        let n = span.min(left as u64).min(init - at) as usize;
        match run.lcn {
            Some(lcn) => v.bytes((lcn + vcn - run.vcn) * cb + within, &mut out[done..done + n])?,
            None => out[done..done + n].fill(0),
        }
        done += n;
    }
    Ok(())
}

/// Bytes of the stream `a` from `offset` into `out`, never past its size.
pub(super) fn read<S: Sectors>(
    v: &mut Ntfs<S>,
    a: &Attr,
    offset: u64,
    out: &mut [u8],
) -> Result<usize, FsError> {
    if a.flags & COMPRESSED != 0 {
        return Err(FsError::Unsupported("a compressed stream"));
    }
    if a.flags & ENCRYPTED != 0 {
        return Err(FsError::Unsupported("an encrypted stream"));
    }
    let total = size(a);
    if offset >= total || out.is_empty() {
        return Ok(0);
    }
    let want = (total - offset).min(out.len() as u64) as usize;
    match a.body {
        Body::Resident(b) => {
            out[..want].copy_from_slice(&b[offset as usize..offset as usize + want])
        }
        Body::NonResident { init, .. } => {
            let runs = runs_of(v, a)?;
            read_runs(v, &runs, init, offset, &mut out[..want])?;
        }
    }
    Ok(want)
}
