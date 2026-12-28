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
//! A card pulled out reads all ones, STATUS.LU among them: every place that
//! reads the link takes it as down, never as a link up 1000 full.

use std::{cell::Cell, rc::Rc};

use nonos_libc::{clear_log, entropy, logged};

use super::bus_master_tests::{claimed, up};

use super::serve::{ask, serve, status};
use super::tx_hang_tests::stalled;
use crate::constants::regs::REG_STATUS;
use crate::constants::status::{link_up, STATUS_FD, STATUS_GONE, STATUS_LU};
use crate::constants::Family;
use crate::model::memory::Memory;
use crate::model::window::i82574;
use crate::protocol::{OP_LINK_STATUS, RESP_HDR_LEN, STATUS_LEN};
use crate::regs::on_read;
use crate::server::link_log::log_change;
use crate::server::tx_watch::check;

const GONE: &str =
    "e1000e: link down: the card does not answer, its registers read as one pulled out does";

#[test]
fn all_ones_is_down_and_only_a_present_lu_is_up() {
    assert!(!link_up(STATUS_GONE));
    assert!(link_up(STATUS_LU) && link_up(STATUS_LU | STATUS_FD | (2 << 6)));
    assert!(!link_up(0) && !link_up(STATUS_FD));
}

#[test]
fn a_card_that_reads_all_ones_is_logged_down_in_its_own_words() {
    clear_log();
    log_change(STATUS_LU | STATUS_FD | (2 << 6));
    log_change(STATUS_GONE);
    log_change(0);
    assert_eq!(logged(), ["e1000e: link up 1000 full", GONE, "e1000e: link down"]);
}

#[test]
fn the_link_status_reply_of_a_card_gone_is_down() {
    let bar = i82574();
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar, Family::I82574, 0x10D3);
    for (value, want) in [(STATUS_LU, 1u8), (STATUS_GONE, 0)] {
        bar.present32(REG_STATUS, value);
        let got = serve(&mut d, &[ask(OP_LINK_STATUS, &[])]);
        assert_eq!(status(&got[0].1), 0);
        assert_eq!(got[0].1[RESP_HDR_LEN + STATUS_LEN], want, "STATUS {value:#x}");
    }
}

#[test]
fn a_full_ring_on_a_card_gone_is_no_hang_to_reset() {
    let _turn = entropy(true);
    let (_part, mut d, _mem) = stalled(STATUS_GONE);
    assert!(!check(&mut d, false), "a card that is gone is not reset as a hung one");
    assert!(!d.tx_watch.expired(), "the clock starts again, as for link down");
}

/// STATUS reads in one bring-up of a card whose link is up, the last of them
/// finish's link read, and the lines it logged; `gone_at` is the read that
/// answers as a card pulled out does.
fn status_reads(gone_at: Option<u32>) -> (u32, Vec<String>) {
    let (bar, _part) = claimed();
    let reads = Rc::new(Cell::new(0u32));
    let n = Rc::clone(&reads);
    let _status = on_read(REG_STATUS, move |v| {
        n.set(n.get() + 1);
        if Some(n.get()) == gone_at {
            STATUS_GONE
        } else {
            v | STATUS_LU
        }
    });
    clear_log();
    up(&bar, &mut Memory::new()).expect("brought up");
    (reads.get(), logged())
}

#[test]
fn a_bring_up_whose_card_reads_all_ones_at_the_end_says_link_down() {
    let _turn = entropy(true);
    let (n, said) = status_reads(None);
    assert!(said.last().unwrap().ends_with(" link=up"), "{said:?}");
    let (_, said) = status_reads(Some(n));
    assert!(said.last().unwrap().ends_with(" link=down"), "{said:?}");
}
