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

//! NVMe client `write_blocks`: under `WRITE_LOCK`, maps 512-byte sectors
//! onto namespace LBAs, writes them in capsule-sized commands and
//! read-patch-writes partial end LBAs.

use alloc::vec;
use spin::Mutex;

use super::super::capability::gate_call;
use super::super::error::DriverNvmeError;
use super::layout::layout;
use super::lba_map::{chunks, plan, Partial, SECTOR};
use super::native::{read_lbas, write_lbas};
use crate::services::lifecycle::transport;

/// Held across a whole write. A write covering part of an LBA reads it,
/// changes the covered bytes and writes it back; two such writes to one LBA
/// at once would each write back the bytes of the other as they were.
static WRITE_LOCK: Mutex<()> = Mutex::new(());

/// Write `data` at 512-byte sector `sector`. The request is mapped onto the
/// namespace LBAs and cut into commands the capsule takes; a part of an
/// LBA at either end is read, patched and written back whole.
pub(in crate::hardware) fn write_blocks(sector: u64, data: &[u8]) -> Result<(), DriverNvmeError> {
    let _caller = gate_call()?;
    if data.is_empty() || !data.len().is_multiple_of(SECTOR) {
        return Err(DriverNvmeError::InvalidArgument);
    }
    let layout = layout()?;
    let plan = plan(sector, data.len(), layout.lba_size).ok_or(DriverNvmeError::OutOfRange)?;
    let lba_bytes = layout.lba_size as usize;
    let _write = transport::lock_yielding(&WRITE_LOCK);
    if let Some(head) = plan.head {
        write_partial(head, lba_bytes, data)?;
    }
    if let Some(whole) = plan.body {
        for (lba, n, offset) in chunks(whole, layout.per_request, layout.lba_size) {
            let at = whole.at + offset;
            write_lbas(lba, n, &data[at..at + n as usize * lba_bytes])?;
        }
    }
    if let Some(tail) = plan.tail {
        write_partial(tail, lba_bytes, data)?;
    }
    Ok(())
}

fn write_partial(p: Partial, lba_bytes: usize, data: &[u8]) -> Result<(), DriverNvmeError> {
    let mut block = vec![0u8; lba_bytes];
    read_lbas(p.lba, 1, &mut block)?;
    block[p.offset..p.offset + p.len].copy_from_slice(&data[p.at..p.at + p.len]);
    write_lbas(p.lba, 1, &block)
}
