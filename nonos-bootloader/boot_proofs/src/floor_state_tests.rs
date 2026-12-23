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

//! What each state of the TPM means for the floor, over the TPM of
//! scripted_tpm.rs: a floor that may have been lost is never taken for a
//! machine without a TPM, and one that never was does not stop a boot.

#[path = "floor_apart_tests.rs"]
mod floor_apart_tests;

use crate::scripted_nv::Index;
use crate::scripted_policy::{covering, raise, read, ELSEWHERE, HERE};
use crate::scripted_tpm::Tpm;
use crate::security::tpm_nv::pair::*;
use crate::security::tpm_nv::pair_read::{pair_read_with, PairRead};

/// A machine whose floor is 3.
pub fn at_three() -> Tpm {
    let mut t = Tpm::new(HERE);
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::Floor { floor: 0, set: true });
    assert!(raise(&mut t, &covering(HERE), 3));
    t
}

fn squat(t: &mut Tpm, index: u32, extra: u32) {
    let public = nv_public(index, AUTHREAD | extra, &[9; 32]);
    t.nv.insert(index, Index { public, value: 0 });
}

#[test]
fn a_floor_reads_back_on_any_boot_path() {
    let mut t = at_three();
    t.pcr4 = ELSEWHERE;
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::Floor { floor: 3, set: false });
    assert!(!raise(&mut t, &covering(HERE), 4), "and rises on an approved one alone");
}

#[test]
fn nothing_written_and_no_way_to_start_is_not_a_lost_floor() {
    let mut t = Tpm::new(ELSEWHERE);
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::NotStarted);
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::NotStarted, "nor on the next boot");
    let mut t = Tpm::new(HERE);
    t.owner_empty = false;
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::NotStarted, "another owner password");
}

#[test]
fn an_index_another_system_defined_is_taken() {
    for index in [COUNTER, BASE] {
        let mut t = Tpm::new(HERE);
        squat(&mut t, index, 1 << 2);
        assert_eq!(read(&mut t, &covering(HERE)), PairRead::Taken, "{index:#x} on a new TPM");
        let mut t = at_three();
        t.nv.remove(&index);
        squat(&mut t, index, 1 << 2);
        assert_eq!(read(&mut t, &covering(HERE)), PairRead::Taken, "{index:#x} over a floor");
        t.clear();
        assert_eq!(read(&mut t, &covering(HERE)), PairRead::Floor { floor: 0, set: true });
    }
}

#[test]
fn an_index_of_the_firmware_stops_nobody_unless_a_floor_was_there() {
    let mut t = Tpm::new(HERE);
    squat(&mut t, COUNTER, PLATFORMCREATE);
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::NotStarted);
    let mut t = at_three();
    squat(&mut t, COUNTER, PLATFORMCREATE);
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::Broken);
}

#[test]
fn a_written_pair_that_gives_no_floor_is_broken() {
    let mut t = at_three();
    t.nv.get_mut(&BASE).unwrap().value = u64::MAX;
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::Broken, "a base above the counter");
    // The counter deleted, and a boot path that cannot start one.
    let mut t = at_three();
    t.nv.remove(&COUNTER);
    t.pcr4 = ELSEWHERE;
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::Broken);
    // The base deleted: its own name, as before.
    let mut t = at_three();
    t.nv.remove(&BASE);
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::BaseDeleted);
}

#[test]
fn a_tpm_that_does_not_answer_is_broken_only_where_a_floor_shows() {
    let mut t = at_three();
    t.mute = vec![0x14E];
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::Broken, "a written pair, no value");
    let mut t = at_three();
    t.mute = vec![0x169];
    assert_eq!(read(&mut t, &covering(HERE)), PairRead::Silent);
    // One index does not answer, and the other shows that a floor ran.
    for index in [COUNTER, BASE] {
        let asks = [&0x169u32.to_be_bytes()[..], &index.to_be_bytes()].concat();
        let submit = |c: &[u8], r: &mut [u8]| {
            (c[6..14] != asks[..]).then(|| at_three().submit(c, r)).flatten()
        };
        assert_eq!(pair_read_with(submit, &covering(HERE), BOOT), PairRead::Broken);
    }
}
