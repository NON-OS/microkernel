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

//! The I/O priority word that ioprio_set checks and ioprio_get reports
//! (call/process/ids/ioprio_word.rs), held to the Linux rules for a
//! process without CAP_SYS_NICE.

use crate::calls::ioprio_word::{
    check, class, effective, level, word, Refusal, CLASS_BE, CLASS_IDLE, CLASS_NONE, CLASS_RT,
};

#[test]
fn the_class_sits_above_bit_thirteen() {
    assert_eq!(word(CLASS_BE, 4), 0x4004);
    assert_eq!((class(0x4004), level(0x4004)), (CLASS_BE, 4));
    assert_eq!(class(word(CLASS_IDLE, 0) | 0x1_0000), CLASS_IDLE, "bits past 15 are not the class");
}

#[test]
fn best_effort_has_eight_levels_and_idle_any() {
    for l in 0..8 {
        assert_eq!(check(word(CLASS_BE, l)), Ok(()));
    }
    assert_eq!(check(word(CLASS_BE, 8)), Err(Refusal::Invalid));
    assert_eq!(check(word(CLASS_IDLE, 0)), Ok(()));
    assert_eq!(check(word(CLASS_IDLE, 7)), Ok(()));
}

#[test]
fn real_time_is_refused_for_privilege_before_its_level() {
    assert_eq!(check(word(CLASS_RT, 0)), Err(Refusal::Privilege));
    assert_eq!(check(word(CLASS_RT, 9)), Err(Refusal::Privilege));
}

#[test]
fn none_takes_no_level_and_no_class_past_idle_exists() {
    assert_eq!(check(0), Ok(()));
    assert_eq!(check(word(CLASS_NONE, 1)), Err(Refusal::Invalid));
    for c in 4..8 {
        assert_eq!(check(word(c, 0)), Err(Refusal::Invalid), "class {c}");
    }
}

#[test]
fn none_follows_the_nice_value() {
    assert_eq!(effective(0, 0), word(CLASS_BE, 4));
    assert_eq!(effective(0, -20), word(CLASS_BE, 0));
    assert_eq!(effective(0, 19), word(CLASS_BE, 7));
    assert_eq!(effective(word(CLASS_NONE, 0), 5), word(CLASS_BE, 5));
}

#[test]
fn a_kept_class_is_reported_as_kept_and_the_lowest_word_is_best() {
    assert_eq!(effective(word(CLASS_IDLE, 0), -20), word(CLASS_IDLE, 0));
    assert_eq!(effective(word(CLASS_BE, 2), 19), word(CLASS_BE, 2));
    assert!(word(CLASS_RT, 7) < word(CLASS_BE, 0));
    assert!(word(CLASS_BE, 7) < word(CLASS_IDLE, 0));
}
