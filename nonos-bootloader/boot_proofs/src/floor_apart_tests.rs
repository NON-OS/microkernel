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

//! A pair with one half deleted or put back empty, which the empty owner
//! password allows until the installer seals the owner. No start approval and
//! no approved path takes what is left for a new TPM.

use crate::floor_state_tests::at_three;
use crate::scripted_nv::Index;
use crate::scripted_policy::{covering, raise, read, read_kept, start, HERE};
use crate::security::tpm_nv::pair::*;
use crate::security::tpm_nv::pair_read::{raise_pair, PairRead};

/// Started again, a counter stands above every value it held: only the
/// deletion of the counter would lock every release out.
#[test]
fn a_deleted_counter_starts_no_floor_above_every_release() {
    for p in [covering(HERE), start()] {
        for gone in [true, false] {
            let mut t = at_three();
            let counter = t.nv.remove(&COUNTER).unwrap();
            if !gone {
                // Defined again by somebody, and not incremented.
                let public = nv_public(
                    COUNTER,
                    COUNTER_ATTRIBUTES,
                    counter.public[12..44].try_into().unwrap(),
                );
                t.nv.insert(COUNTER, Index { public, value: 0 });
            }
            t.sent.clear();
            for _ in 0..2 {
                assert_eq!(read(&mut t, &p), PairRead::Broken);
                assert!(!raise(&mut t, &p, 4));
            }
            assert!(!t.sent.contains(&0x12A) && !t.sent.contains(&0x134), "nothing started");
        }
    }
}

/// The base deleted and defined again reads as a start that was cut off. The
/// shadow tells the two apart; without one the floor starts again at 0.
#[test]
fn a_base_put_back_empty_is_a_deleted_one_where_a_floor_ran() {
    for p in [covering(HERE), start()] {
        let mut t = at_three();
        let base = t.nv.remove(&BASE).unwrap();
        let public = nv_public(BASE, BASE_ATTRIBUTES, base.public[12..44].try_into().unwrap());
        t.nv.insert(BASE, Index { public, value: 0 });
        assert_eq!(read_kept(&mut t, &p, true), PairRead::BaseDeleted);
        let kept = Pair { kept: true, ..BOOT };
        assert!(!raise_pair(|c: &[u8], r: &mut [u8]| t.submit(c, r), &p, kept, 4));
        assert_eq!(read_kept(&mut t, &p, true), PairRead::BaseDeleted, "nothing was written");
        assert_eq!(read(&mut t, &p), PairRead::Floor { floor: 0, set: true });
    }
    // A TPM clear is the way back: both are gone, and the pair starts again.
    let mut t = at_three();
    t.clear();
    assert_eq!(read_kept(&mut t, &start(), true), PairRead::Floor { floor: 0, set: true });
}
