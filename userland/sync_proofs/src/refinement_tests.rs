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

//! Differential proofs: the real seqlock arithmetic, included via `#[path]`,
//! run against the executable spec over sampled inputs. Any drift from the
//! properties the Lean model states breaks the build.

use crate::seqlock::pure as sq;
use crate::spec;

// Seqlock: verification/lean Nonos/Seqlock.lean.

#[test]
fn read_valid_agrees_with_spec() {
    for before in 0..1500u32 {
        for after in 0..1500u32 {
            assert_eq!(sq::read_valid(before, after), spec::seq_read_valid(before, after));
        }
    }
}

#[test]
fn a_write_pair_goes_odd_then_even() {
    for start in (0..200_000u32).step_by(2) {
        assert!(sq::is_stable(start));
        let mid = sq::bump(start);
        let end = sq::bump(mid);
        assert!(!sq::is_stable(mid), "the sequence is odd while a write is in flight");
        assert!(sq::is_stable(end), "the sequence is even once the write completes");
    }
}

#[test]
fn a_torn_read_is_always_rejected() {
    for before in 0..1500u32 {
        for after in 0..1500u32 {
            if before % 2 == 1 || before != after {
                assert!(!sq::read_valid(before, after), "an in-progress or changed read must be rejected");
            }
        }
    }
}
