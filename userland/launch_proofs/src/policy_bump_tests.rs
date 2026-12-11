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

//! The admin push with kind 4 (a bump, no value): the appearance epoch id
//! moves the epoch of the clock page on by one and answers E_OK; every other id,
//! a kept field included, answers E_INVAL and leaves every page word as
//! it was. The kernel bump and errno mapping run here as the router calls
//! them, `map_err(bump(id))`.

use core::sync::atomic::Ordering;

use super::super::errno::{E_FAULT, E_INVAL, E_NOSYS, E_OK};
use super::map_err::map_err;
use crate::clock_layout::{self as k, W_APPEARANCE, W_SEQ};
use crate::sys::clock::page::PAGE;
use crate::sys::policy::bump::{bump, APPEARANCE_EPOCH};
use crate::sys::policy::push::PolicyPushError as E;

fn words() -> Vec<u64> {
    PAGE.iter().map(|w| w.load(Ordering::Acquire)).collect()
}

#[test]
fn only_the_appearance_id_bumps_and_every_other_leaves_the_page() {
    let v = k::Values { flags: k::FLAG_USER_COUNTER, hz: 1_000, boot_count: 9 };
    k::publish(&PAGE, &v);
    let others = [0, 1, 2, 3, 4, 5, 7, 8, 0x0106, 0x0600, 0x0001_0006, u32::MAX];
    for id in others {
        let before = words();
        assert_eq!(map_err(bump(id)), E_INVAL, "id {id:#x} is not refused");
        assert_eq!(words(), before, "id {id:#x} moved a page word");
    }
    for n in 1..=3u64 {
        let before = words();
        assert_eq!(map_err(bump(APPEARANCE_EPOCH)), E_OK);
        let after = words();
        assert_eq!(after[W_APPEARANCE], before[W_APPEARANCE] + 1, "bump {n}");
        assert_eq!(after[W_SEQ], before[W_SEQ] + 2, "bump {n} left the sequence odd");
        for (i, (a, b)) in after.iter().zip(&before).enumerate() {
            assert!(i == W_APPEARANCE || i == W_SEQ || a == b, "bump {n} moved word {i}");
        }
    }
}

#[test]
fn every_push_error_answers_e_inval_and_nothing_else() {
    for e in [E::UnknownField, E::WrongType, E::InvalidValue] {
        assert_eq!(map_err(Err(e)), E_INVAL);
    }
    assert!(![E_OK, E_FAULT, E_NOSYS].contains(&E_INVAL));
}
