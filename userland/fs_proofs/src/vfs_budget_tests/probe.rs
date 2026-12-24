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

//! NKA-2026-076: a client that grows a file until the budget refuses it
//! learns what every other file holds to FULL_STEP (16 MiB) only, never to
//! the byte (`capsule_vfs/src/store/fdtable/budget.rs`).

use super::{file, A, B, MIB};
use crate::vfs_store::{Store, DATA_BYTES_MAX, FULL_STEP};

/// Whether A can grow a file to `size` beside `others` bytes of B: the
/// question a probing client asks with each truncate.
fn fits(others: usize, size: usize) -> bool {
    let mut s = Store::new();
    assert!(s.install_chunk("/tmp/b", 0, &vec![2u8; others], B, true).is_ok());
    let _ = file(&mut s, "/tmp/probe", A);
    s.truncate("/tmp/probe", size as u64).is_ok()
}

/// The largest file beside `others` bytes is the budget less `others`
/// rounded down to FULL_STEP: one size fits, the next byte does not.
fn largest_is(others: usize, largest: usize) -> bool {
    fits(others, largest) && !fits(others, largest + 1)
}

#[test]
fn a_probe_learns_other_files_to_the_step_only() {
    let one = DATA_BYTES_MAX;
    for others in [MIB, 5 * MIB, 5 * MIB + 4096, 9 * MIB, FULL_STEP - 1] {
        assert!(largest_is(others, one), "{others} bytes beside it show finer than a step");
    }
    let two = DATA_BYTES_MAX - FULL_STEP;
    for others in [FULL_STEP, FULL_STEP + 1, 17 * MIB, 31 * MIB] {
        assert!(largest_is(others, two), "{others} bytes beside it show finer than a step");
    }
}
