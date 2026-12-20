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

//! The clusters of a stream: a run from its first cluster when its entry
//! says no chain is kept (NoFatChain), else the allocation table followed.
//! Only as many clusters as the stream needs are asked for; a cluster met
//! twice in a chain is a loop and is refused.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::volume::ExFat;
use crate::{FsError, Sectors};

const END: u32 = 0xFFFF_FFFF;
const BAD: u32 = 0xFFFF_FFF7;

/// `want` clusters from `first`; with `exact` false (the root, which has no
/// length of its own) a chain may end sooner, and must end by `want`.
pub(super) fn clusters<S: Sectors>(
    v: &mut ExFat<S>,
    first: u32,
    want: usize,
    contiguous: bool,
    exact: bool,
) -> Result<Vec<u32>, FsError> {
    let top = v.geo.clusters as u64 + 1;
    if want == 0 {
        return Ok(Vec::new());
    }
    if first < 2 || first as u64 > top {
        return Err(FsError::Corrupt("cluster out of range"));
    }
    if contiguous {
        let last = first as u64 + want as u64 - 1;
        if last > top {
            return Err(FsError::Corrupt("run past the cluster heap"));
        }
        return Ok((first..=last as u32).collect());
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut at = first;
    loop {
        if out.len() == want {
            if exact {
                return Ok(out);
            }
            return Err(FsError::Corrupt("directory past 256 MiB"));
        }
        if !seen.insert(at) {
            return Err(FsError::Corrupt("chain loops"));
        }
        out.push(at);
        let mut b = [0u8; 4];
        v.table_bytes(v.geo.fat_offset + at as u64 * 4, &mut b)?;
        match u32::from_le_bytes(b) {
            END if exact && out.len() < want => {
                return Err(FsError::Corrupt("chain shorter than its stream"))
            }
            END => return Ok(out),
            BAD => return Err(FsError::Corrupt("chain runs into a bad cluster")),
            n if n < 2 || n as u64 > top => return Err(FsError::Corrupt("link out of range")),
            n => at = n,
        }
    }
}
