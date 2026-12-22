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

//! The table of one bundle, read through the kernel and checked with the
//! one parser of the format before vfs keeps it. Its size comes from the
//! header, which lies in the first chunk the kernel checks, and is held to
//! the room the budget leaves before anything is allocated.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{table_len, Table, HEADER_LEN};

use super::calls::{read, Fault};
use super::listing::Listed;
use crate::store::StoreError;

/// The most one kernel read answers.
const PIECE: usize = 1 << 20;

/// Why a table is not kept.
pub(super) enum Why {
    /// The bundle can never be served this boot.
    Refused(&'static str),
    /// Ask again later; this error goes to the client now.
    Later(StoreError),
}

/// The checked table of bundle `index`, at most `room` bytes.
pub(super) fn read_table(index: usize, listed: &Listed, room: usize) -> Result<Table, Why> {
    let header_len = u64::try_from(HEADER_LEN).map_err(|_| Why::Later(StoreError::Io))?;
    if listed.body_len < header_len {
        return Err(Why::Refused("a body shorter than its header"));
    }
    let mut header = [0u8; HEADER_LEN];
    fetch(index, 0, &mut header)?;
    let need = table_len(&header).map_err(|_| Why::Refused("its header"))?;
    let fits = u64::try_from(need).is_ok_and(|n| n <= listed.body_len);
    if !fits {
        return Err(Why::Refused("a table past its body"));
    }
    if need > room {
        return Err(Why::Refused("a table past the budget"));
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(need).map_err(|_| Why::Later(StoreError::Full))?;
    bytes.resize(need, 0);
    let mut at = 0u64;
    for piece in bytes.chunks_mut(PIECE) {
        fetch(index, at, piece)?;
        let len = u64::try_from(piece.len()).map_err(|_| Why::Later(StoreError::Io))?;
        at = at.checked_add(len).ok_or(Why::Later(StoreError::Io))?;
    }
    let table = Table::parse(bytes, listed.body_len).map_err(|_| Why::Refused("its table"))?;
    if *table.index().name() != listed.name {
        return Err(Why::Refused("a header naming another bundle"));
    }
    Ok(table)
}

fn fetch(index: usize, at: u64, buf: &mut [u8]) -> Result<(), Why> {
    read(index, at, buf).map_err(|fault| match fault {
        Fault::Refused => Why::Refused("a chunk failed its hash"),
        Fault::Busy => Why::Later(StoreError::WouldBlock),
        Fault::Past | Fault::Denied | Fault::Io => Why::Later(StoreError::Io),
    })
}
