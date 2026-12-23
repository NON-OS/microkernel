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

//! A deleted base is refused, not defined again (NKA-2026-006). Before the
//! installer seals the owner, the empty owner password deletes the pair
//! base, and the loader used to define it again from the counter: the floor
//! began again at 0. A written counter with no base now reads as deleted, and
//! a TPM clear, which deletes both, is the way back.

use super::floor_release::here;
use super::swtpm::Swtpm;
use super::tools::{attempt, tool};
use crate::loader_floor::floor_seq::{floor_with, raise_with};
use crate::loader_floor::name_check::Found;
use crate::loader_floor::pair::BOOT;
use crate::loader_floor::pair_read::{base_start, pair_read_with, BaseStart, PairRead};
use crate::security::tpm::transact;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the swtpm of the test, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

/// Every base the name check can find, beside a counter written or not.
#[test]
fn the_rule_over_every_base_and_counter() {
    let bases = [
        Found::Absent,
        Found::Ours { written: false },
        Found::Ours { written: true },
        Found::Foreign,
        Found::Firmware,
        Found::Silent,
    ];
    for counter_written in [false, true] {
        for base in bases {
            let want = match (base, counter_written) {
                (Found::Ours { written }, _) => BaseStart::Use { written },
                (Found::Absent, true) => BaseStart::Deleted,
                (Found::Absent, false) => BaseStart::Define,
                (Found::Foreign | Found::Firmware | Found::Silent, _) => BaseStart::Unusable,
            };
            assert_eq!(base_start(counter_written, base), want, "{counter_written} {base:?}");
        }
    }
}

#[test]
fn a_deleted_base_is_refused_and_a_clear_starts_the_pair_again() {
    let Some(t) = Swtpm::start("a_deleted_base_is_refused_and_a_clear_starts_the_pair_again")
    else {
        panic!("swtpm is needed: this test proves the loader's refusal");
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 3), "release 3 boots");
    assert!(
        attempt(&t, "tpm2_nvundefine", &["0x01000023", "-C", "o"]),
        "the empty owner deletes the base"
    );

    assert_eq!(
        pair_read_with(submit, &p, BOOT),
        PairRead::BaseDeleted,
        "a written counter without its base"
    );
    assert_eq!(floor_with(submit, &p), None, "no floor is read from it");
    assert!(!raise_with(submit, &p, 1), "and nothing raises it");
    assert!(!attempt(&t, "tpm2_nvreadpublic", &["0x01000023"]), "the base was not defined again");

    tool(Some(&t), "tpm2_clear", &["-c", "p"]);
    let p = here(&t);
    assert_eq!(
        pair_read_with(submit, &p, BOOT),
        PairRead::Floor { floor: 0, set: true },
        "a clear starts it again"
    );
    assert!(raise_with(submit, &p, 3), "and the release raises it, held meanwhile by the shadow");
    assert_eq!(floor_with(submit, &p), Some(3));
}

/// A new TPM defines the base before the first increment of the counter, so the
/// rule never takes a fresh pair for a deleted one.
#[test]
fn a_new_tpm_defines_the_base_before_the_counter_is_written() {
    let Some(t) = Swtpm::start("a_new_tpm_defines_the_base_before_the_counter_is_written") else {
        panic!("swtpm is needed: this test proves the define order");
    };
    let other = super::floor_release::policy(7, &[[0xEE; 32]]);
    assert_eq!(
        pair_read_with(submit, &other, BOOT),
        PairRead::NotStarted,
        "an unapproved loader cannot start it"
    );
    assert!(attempt(&t, "tpm2_nvreadpublic", &["0x01000023"]), "but the base is defined already");
    assert_eq!(
        pair_read_with(submit, &here(&t), BOOT),
        PairRead::Floor { floor: 0, set: true },
        "not a deleted base"
    );
}
