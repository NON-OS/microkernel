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
//! How a pairing from the page came out: a device paired in this page's
//! window, and a question or a wait on the device unanswered for 30 s, each
//! said once on serial and cleared by the next PAIR.

use super::fixture::{answered, asked, bond, list, two_bonds, KB, MOUSE};
use crate::bluetooth::panel::outcome::*;
use crate::bluetooth::panel::{mark_asked, outcome_news, pairing_news, stuck, Request};
use nonos_bt_proto::ops::*;
use nonos_bt_proto::{Asked, Link, NO_PLACE};

const PEN: [u8; 6] = [1, 2, 3, 4, 5, 6];

fn pair(p: &mut crate::bluetooth::panel::Panel, now_ms: i64) {
    p.did(&Request::new(OP_PAIR, &[]), E_OK, now_ms);
}

fn three_bonds() -> Vec<u8> {
    list(&[bond(1, KB, true, false), bond(0, MOUSE, false, true), bond(0, PEN, true, true)])
}

#[test]
fn a_bond_new_in_this_window_reads_as_paired_once() {
    let mut p = answered(SCANNING, Link::WINDOW);
    two_bonds(&mut p);
    assert!(!p.paired, "the devices listed when the page opened");
    pair(&mut p, 1_000);
    two_bonds(&mut p);
    assert!(!p.paired, "the same list again pairs nothing");
    assert!(p.took_bonds(&three_bonds()));
    assert!(p.paired);
    assert_eq!(outcome_news(&mut p, 2_000), Some(PAIRED_SAID));
    assert_eq!(outcome_news(&mut p, 2_250), None, "said once");
    pair(&mut p, 3_000);
    assert!(!p.paired, "the next PAIR starts afresh");
}

/// The window shuts as the device bonds: LINK is read before BONDS, so a
/// bond that comes with the window shut is still this window's.
#[test]
fn a_bond_as_the_window_shuts_is_still_this_windows() {
    let mut p = answered(SCANNING, Link::WINDOW);
    two_bonds(&mut p);
    pair(&mut p, 1_000);
    assert!(p.took_link(&Link { state: READY, flags: 0, place: NO_PLACE }.write()));
    assert!(p.window_closed);
    assert!(p.took_bonds(&three_bonds()));
    assert!(p.paired);
    assert_eq!(pairing_news(&mut p), None, "paired, not a window that ran out");
}

#[test]
fn bonds_with_no_window_from_this_page_pair_nothing() {
    let mut p = answered(SCANNING, Link::WINDOW);
    assert!(p.took_bonds(&three_bonds()));
    assert!(!p.paired, "the first list is what was there");
    let mut q = answered(SCANNING, 0);
    two_bonds(&mut q);
    assert!(q.took_bonds(&three_bonds()));
    assert!(!q.paired, "another Settings window's pairing");
}

#[test]
fn a_question_unanswered_for_30_s_says_try_again_once() {
    let mut p = answered(SCANNING, Link::WINDOW | Link::WAITING);
    mark_asked(&mut p, 1_000);
    asked(&mut p, Asked::Confirm(123_456));
    mark_asked(&mut p, 2_000);
    assert!(!stuck(&p, 2_000 + ASK_STUCK_MS - 1), "a new question waits afresh");
    assert!(stuck(&p, 2_000 + ASK_STUCK_MS));
    assert_eq!(outcome_news(&mut p, 2_000 + ASK_STUCK_MS), Some(STUCK_SAID));
    assert_eq!(outcome_news(&mut p, 2_250 + ASK_STUCK_MS), None, "said once");
    asked(&mut p, Asked::Enter);
    mark_asked(&mut p, 40_000);
    assert!(!stuck(&p, 40_000 + ASK_STUCK_MS - 1));
    assert!(p.took_link(&Link { state: SCANNING, flags: Link::WINDOW, place: NO_PLACE }.write()));
    asked(&mut p, Asked::None);
    mark_asked(&mut p, 80_000);
    assert!(!stuck(&p, 200_000), "nothing waits: nothing to time out");
    assert_eq!(p.asked_from_ms, None);
}

#[test]
fn a_wait_on_the_device_alone_times_out_too() {
    let mut p = answered(SECURING, Link::WAITING);
    mark_asked(&mut p, 0);
    assert!(stuck(&p, ASK_STUCK_MS));
    pair(&mut p, ASK_STUCK_MS);
    mark_asked(&mut p, ASK_STUCK_MS);
    assert!(!stuck(&p, ASK_STUCK_MS + 1), "the next PAIR waits afresh");
}

#[test]
fn every_outcome_fits_its_row() {
    for words in [PAIRED, PAIRED_ANOTHER, STUCK, TRY_AGAIN, PAIRED_SAID, STUCK_SAID] {
        assert!(words.len() <= 40, "{words}");
    }
}
