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

//! The clock of the give-up line (src/hardware/block_device/wait.rs): it
//! runs from the first refusal and is never moved later.

use core::sync::atomic::AtomicU64;

use super::wait_since::{over, stamp};

#[test]
fn the_wait_runs_from_the_first_refusal() {
    let since = AtomicU64::new(0);
    assert!(!over(&since, 40_000, 15_000), "no refusal yet");
    stamp(&since, 1_000);
    stamp(&since, 30_000);
    assert!(!over(&since, 15_999, 15_000));
    assert!(over(&since, 16_000, 15_000), "15 s after the first, not the last");
}
