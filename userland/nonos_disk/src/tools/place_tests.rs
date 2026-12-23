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

//! The bound of `place`, apart from the check of `ToolsCopy::new` that
//! normally keeps it from being met: a copy whose partition is smaller
//! than its plan stops at the first transfer past it, writing nothing
//! there.

use alloc::vec::Vec;

use super::copy::ToolsCopy;
use super::error::ToolsError;
use super::phase::{Phase, STREAM};
use super::plan::ToolsPlan;

fn copy(partition: u64) -> ToolsCopy {
    let plan = ToolsPlan { bundles: Vec::new(), list: alloc::vec![0; 4096], len: 4096 };
    let buf = alloc::vec![0u8; STREAM];
    let phase = Phase::Clear;
    ToolsCopy { plan, first: 2048, partition, phase, hashes: Vec::new(), buf, done: 0, total: 0 }
}

#[test]
fn a_transfer_inside_the_partition_is_placed() {
    assert_eq!(copy(8192).place(4096, 4096), Ok(2056));
    assert_eq!(copy(8192).place(0, 512), Ok(2048));
}

#[test]
fn a_transfer_past_the_partition_is_refused() {
    assert_eq!(copy(8192).place(4096, 4608), Err(ToolsError::Outside { offset: 4096 }));
    assert_eq!(copy(4096).place(512, 4096), Err(ToolsError::Outside { offset: 512 }));
    assert_eq!(copy(4096).place(u64::MAX, 1), Err(ToolsError::Overflow));
}

#[test]
fn a_transfer_off_a_sector_is_refused() {
    assert_eq!(copy(8192).place(100, 412), Err(ToolsError::Outside { offset: 100 }));
    assert_eq!(copy(8192).place(512, 100), Err(ToolsError::Outside { offset: 512 }));
}
