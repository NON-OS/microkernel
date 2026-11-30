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

use alloc::vec;

use crate::discover::lookup_port;
use crate::wire::{call_payload, read_u64, HDR_LEN, NCLP_MAGIC};

const OP_GENERATION: u16 = 0x0008;
const STATUS_LEN: usize = 4;

/// The clipboard's generation now, and whether this process' own copy or
/// clear is the one that set it. Bumped by every copy and clear, so a
/// caller can tell its own write from one that raced it in.
pub fn clipboard_generation() -> Result<(u64, bool), &'static str> {
    let port = lookup_port(b"clipboard").ok_or("clipboard not available")?;
    let mut rx = vec![0u8; HDR_LEN + STATUS_LEN + 9];
    let total = call_payload(port, NCLP_MAGIC, OP_GENERATION, 0, &[], &mut rx)?;
    let base = HDR_LEN + STATUS_LEN;
    if total < base + 9 {
        return Err("short reply");
    }
    let generation = read_u64(&rx, base)?;
    Ok((generation, rx[base + 8] != 0))
}
