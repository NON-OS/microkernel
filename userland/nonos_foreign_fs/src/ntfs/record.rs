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

//! MFT records. Record 0 is read where the boot sector says the MFT starts;
//! its data stream then places every other record. A record is read whole,
//! its update sequence applied, and refused unless it is in use and carries
//! the sequence number the reference to it holds.

use alloc::vec;
use alloc::vec::Vec;

use super::attr::{attrs, DATA};
use super::data::{read_runs, runs_of};
use super::fixup::apply;
use super::runs::Run;
use super::volume::Ntfs;
use crate::le::u16_at;
use crate::{FsError, Sectors};

const IN_USE: u16 = 1;
pub(super) const IS_DIR: u16 = 2;

/// The runs and initialized length of the MFT, from record 0.
pub(super) fn mft<S: Sectors>(v: &mut Ntfs<S>) -> Result<(Vec<Run>, u64), FsError> {
    let mut rec = vec![0u8; v.geo.record_bytes as usize];
    v.bytes(v.geo.mft_lcn * v.geo.cluster_bytes as u64, &mut rec)?;
    apply(&mut rec, b"FILE")?;
    let list = attrs(&rec)?;
    let data = list.iter().find(|a| a.kind == DATA && a.name.is_empty());
    let data = data.ok_or(FsError::Corrupt("MFT without data"))?;
    let runs = runs_of(v, data)?;
    match data.body {
        super::attr::Body::NonResident { init, .. } if !runs.is_empty() => Ok((runs, init)),
        _ => Err(FsError::Corrupt("MFT data")),
    }
}

/// The record a file reference names: its low 48 bits are the record, its
/// high 16 the sequence number the record must still carry.
pub(super) fn read<S: Sectors>(v: &mut Ntfs<S>, reference: u64) -> Result<Vec<u8>, FsError> {
    let (n, seq) = (reference & 0xFFFF_FFFF_FFFF, (reference >> 48) as u16);
    let rb = v.geo.record_bytes as u64;
    let at = n.checked_mul(rb).filter(|&a| a + rb <= v.mft_init);
    let at = at.ok_or(FsError::Corrupt("record outside the MFT"))?;
    let mut rec = vec![0u8; rb as usize];
    let runs = core::mem::take(&mut v.mft);
    let got = read_runs(v, &runs, v.mft_init, at, &mut rec);
    v.mft = runs;
    got?;
    apply(&mut rec, b"FILE")?;
    if u16_at(&rec, 22) & IN_USE == 0 {
        return Err(FsError::Corrupt("record not in use"));
    }
    if seq != 0 && u16_at(&rec, 16) != seq {
        return Err(FsError::Corrupt("stale file reference"));
    }
    Ok(rec)
}
