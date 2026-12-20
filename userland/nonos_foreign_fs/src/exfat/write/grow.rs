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

//! A directory grown by one zeroed cluster when it has no free run left. A
//! directory kept as one run without a chain gets its chain written first,
//! since the new cluster need not follow the run; its home then says so,
//! and says the new length.

use alloc::vec;

use super::super::volume::ExFat;
use super::alloc_map::{free, link, mark, END};
use super::dir::Dir;
use super::meta::Meta;
use super::place::write_slots;
use super::sets::seal;
use crate::{write_at, FsError, SectorsMut};

const NO_FAT_CHAIN: u8 = 0x02;

pub(super) fn grow<S: SectorsMut>(v: &mut ExFat<S>, m: &Meta, d: &mut Dir) -> Result<(), FsError> {
    let cl = v.geo.cluster_bytes as u64;
    if d.at.len() as u64 * 32 + cl > 256 << 20 {
        return Err(FsError::NoSpace);
    }
    let new = free(v, m, 1)?[0];
    let base = v.cluster_offset(new);
    write_at(v.dev_mut(), base, &vec![0u8; cl as usize])?;
    mark(v, m, new, true)?;
    link(v, m, new, END)?;
    if d.contiguous {
        for w in d.clusters.windows(2) {
            link(v, m, w[0], w[1])?;
        }
    }
    let last = *d.clusters.last().ok_or(FsError::Corrupt("empty directory"))?;
    link(v, m, last, new)?;
    if let Some(h) = d.home.as_mut() {
        let s = &mut h.raw[32..64];
        s[1] &= !NO_FAT_CHAIN;
        let size =
            u64::from_le_bytes(s[24..32].try_into().map_err(|_| FsError::Corrupt("stream"))?) + cl;
        s[8..16].copy_from_slice(&size.to_le_bytes());
        s[24..32].copy_from_slice(&size.to_le_bytes());
        seal(&mut h.raw);
        write_slots(v, &h.at, &h.raw)?;
    }
    d.contiguous = false;
    d.clusters.push(new);
    d.raw.extend(core::iter::repeat_n(0u8, cl as usize));
    d.at.extend((0..cl / 32).map(|k| base + 32 * k));
    Ok(())
}
