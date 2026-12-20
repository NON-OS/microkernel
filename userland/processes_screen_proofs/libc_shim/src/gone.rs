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

//! One pid taken out of the table the demo shim writes, as the kernel would
//! leave it once that process has ended: its row gone, the rows after it
//! moved up, and the count in the header one less.

use core::cell::Cell;

/// The header and one row of the table, in bytes (ProcStatHeader and
/// ProcStatEntry); the pid is a row first field, the count follows the
/// header u64 tick count.
const HEADER: usize = 184;
const ROW: usize = 136;
const COUNT_AT: usize = 8;

std::thread_local! {
    static GONE: Cell<u32> = const { Cell::new(0) };
}

/// End `pid` on this thread's machine: no later read of the table lists it.
pub fn end(pid: u32) {
    GONE.with(|g| g.set(pid));
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The `n` rows the shim wrote into `b`, less the ended one; the count
/// returned, as the call returns it.
pub fn drop_from(b: &mut [u8], n: i64) -> i64 {
    let pid = GONE.with(|g| g.get());
    if pid == 0 || n <= 0 {
        return n;
    }
    if b.len() < HEADER + ROW {
        // A count of the table, asked with no room: one fewer now.
        return n - 1;
    }
    let rows = n as usize;
    let Some(i) = (0..rows).find(|&i| le32(b, HEADER + i * ROW) == pid) else { return n };
    let (at, end) = (HEADER + i * ROW, HEADER + rows * ROW);
    b.copy_within(at + ROW..end, at);
    b[end - ROW..end].fill(0);
    let count = le32(b, COUNT_AT) - 1;
    b[COUNT_AT..COUNT_AT + 4].copy_from_slice(&count.to_le_bytes());
    n - 1
}
