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

//! What a machine that stayed on says: that it is safe to switch off, and
//! how far the wipe went, never more than it did. And which CPUs a shootdown
//! round no longer waits for.

use super::cpu::types::CpuState;
use super::last_words::{Wiped, SAFE};

#[test]
fn the_last_words_claim_no_more_than_the_wipe_did() {
    assert_eq!(SAFE, b"It is safe to switch off now.");
    let words = |w: Wiped| std::str::from_utf8(w.words()).unwrap();
    assert!(words(Wiped::Whole).starts_with("Memory is wiped, "));
    assert!(words(Wiped::Partly).contains("except for the parts the serial log names"));
    assert!(words(Wiped::HeapOnly).ends_with("the memory of programs is not."));
}

#[test]
fn a_round_waits_for_every_cpu_but_one_that_never_runs_again() {
    for (state, never) in [
        (CpuState::Offline, true),
        (CpuState::Starting, false),
        (CpuState::Online, false),
        (CpuState::GoingOffline, false),
        (CpuState::Halted, true),
    ] {
        assert_eq!(state.never_answers(), never, "{state:?}");
        assert_eq!(CpuState::from(state as u8), state);
    }
}
