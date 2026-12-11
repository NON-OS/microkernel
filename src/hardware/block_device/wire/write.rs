// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Block-wire `write_blocks`: writes 512-byte sectors to a unit in
//! driver-sized requests, refusing a read-only medium and read-patch-writing
//! partial end blocks.

use alloc::vec;

use super::error::WireError;
use super::gate::gate;
use super::layout::layout;
use super::lba_map::{chunks, Partial};
use super::native::{read_lbas, write_lbas};
use super::span::span;
use super::target::Target;
use crate::services::lifecycle::transport;

/// Write `data` at 512-byte sector `sector` of endpoint `index` disk, cut
/// into requests the driver takes. A part of a block at either end is read,
/// patched and written back whole.
pub(super) fn write_blocks(
    index: u8,
    unit: u16,
    sector: u64,
    data: &[u8],
) -> Result<(), WireError> {
    let t = gate(index, unit)?;
    let layout = layout(t)?;
    if layout.read_only {
        return Err(WireError::ReadOnly);
    }
    let plan = span(layout.lba_bytes, layout.lba_count, sector, data.len())?;
    let lba_bytes = layout.lba_bytes as usize;
    let _write = transport::lock_yielding(&t.e.slot.write);
    if let Some(head) = plan.head {
        write_partial(t, head, lba_bytes, data)?;
    }
    if let Some(whole) = plan.body {
        for (lba, n, offset) in chunks(whole, layout.per_request, layout.lba_bytes) {
            let at = whole.at + offset;
            write_lbas(t, lba, n, &data[at..at + n as usize * lba_bytes])?;
        }
    }
    if let Some(tail) = plan.tail {
        write_partial(t, tail, lba_bytes, data)?;
    }
    Ok(())
}

fn write_partial(t: Target, p: Partial, lba_bytes: usize, data: &[u8]) -> Result<(), WireError> {
    let mut block = vec![0u8; lba_bytes];
    read_lbas(t, p.lba, 1, &mut block)?;
    block[p.offset..p.offset + p.len].copy_from_slice(&data[p.at..p.at + p.len]);
    write_lbas(t, p.lba, 1, &block)
}
