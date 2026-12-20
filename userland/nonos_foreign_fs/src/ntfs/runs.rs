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

//! A run list: pairs of a length and a cluster offset from the run before,
//! each packed in as few bytes as it needs. A run with no offset is sparse.
//! Every run must lie on the volume.

use alloc::vec::Vec;

use crate::FsError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Run {
    pub vcn: u64,
    pub len: u64,
    /// None for a sparse run, which reads as zero.
    pub lcn: Option<u64>,
}

fn bad() -> FsError {
    FsError::Corrupt("run list")
}

pub(super) fn decode(list: &[u8], first_vcn: u64, clusters: u64) -> Result<Vec<Run>, FsError> {
    let mut out = Vec::new();
    let (mut i, mut vcn, mut lcn) = (0usize, first_vcn, 0i64);
    while i < list.len() && list[i] != 0 {
        let (ln, on) = ((list[i] & 0xF) as usize, (list[i] >> 4) as usize);
        if !(1..=8).contains(&ln) || on > 8 || i + 1 + ln + on > list.len() {
            return Err(bad());
        }
        let mut len = 0u64;
        for (k, &b) in list[i + 1..i + 1 + ln].iter().enumerate() {
            len |= (b as u64) << (8 * k);
        }
        let at = i + 1 + ln;
        let mut delta = 0i64;
        for (k, &b) in list[at..at + on].iter().enumerate() {
            delta |= (b as i64) << (8 * k);
        }
        if on > 0 && on < 8 && list[at + on - 1] & 0x80 != 0 {
            delta |= -1i64 << (8 * on);
        }
        let run_lcn = if on == 0 {
            None
        } else {
            lcn = lcn.checked_add(delta).filter(|&l| l >= 0).ok_or_else(bad)?;
            let l = lcn as u64;
            if len == 0 || l.checked_add(len).is_none_or(|end| end > clusters) {
                return Err(FsError::Corrupt("run outside the volume"));
            }
            Some(l)
        };
        out.push(Run { vcn, len, lcn: run_lcn });
        vcn = vcn.checked_add(len).ok_or_else(bad)?;
        i = at + on;
    }
    Ok(out)
}
