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
//! What the import tests share: a surface frames and an import of them.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use super::runs::{runs, PAGE};
use super::table_rule::Import;

pub const IOVA: u64 = 0x10_0000;

/// The frames of a surface, scattered as user pages are: two runs and a lone page.
pub fn frames() -> Vec<u64> {
    vec![0x8_0000, 0x8_1000, 0x8_2000, 0x20_0000, 0x20_1000, 0x5_0000]
}

pub fn import(id: u64, pid: u32, device_id: u64, handle: u64) -> Import {
    let r = runs(frames().into_iter());
    let length = frames().len() as u64 * PAGE;
    Import {
        id,
        pid,
        lender: pid,
        device_writes: false,
        device_id,
        epoch: 1,
        handle,
        iova: IOVA + id * 0x10_0000,
        length,
        runs: r,
    }
}
