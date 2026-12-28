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

//! An eject notice from the kernel: the card in the e1000e-nic-pull row
//! stayed held by this driver, so firmware waited on it and never ejected
//! it. The card is now stopped and given back, and the capsule ends; any
//! other message from the kernel, or a notice for another card, is not one.

use std::panic::{catch_unwind, AssertUnwindSafe};

use nonos_libc::{
    clear_log, entropy, given_back, line_up_requests, logged, replies, EXITED, SERVED,
};

use super::bus_master_tests::{claimed, up};
use super::serve::{ask, serve, status};
use crate::constants::regs::{REG_RCTL, REG_TCTL};
use crate::constants::rxtx::{RCTL_EN, TCTL_EN};
use crate::model::memory::Memory;
use crate::protocol::{E_INVAL, OP_HEALTHCHECK};
use crate::server::eject::ASKED;
use crate::server::runner::run;

// The kernel's notices, as the kernel builds them.
#[path = "../../../../src/hardware/broker/acpi/dgon_wire.rs"]
mod dgon_wire;
use crate::notice::eject_wire::WHY_EJECT;
use dgon_wire::{dgon_encode, dgon_parse, Dgon, WHY_GONE};

fn notice(why: u16, device_id: u64) -> Vec<u8> {
    dgon_encode(Dgon { why, device_id }).to_vec()
}

/// The loop over `requests`, and how it ended.
fn ended(d: &mut crate::setup::Driver, requests: &[(u32, Vec<u8>)]) -> String {
    line_up_requests(requests);
    let out = catch_unwind(AssertUnwindSafe(|| run(d)));
    *out.expect_err("the loop never returns").downcast::<String>().expect("a message")
}

#[test]
fn an_eject_notice_for_this_card_stops_it_gives_it_back_and_ends() {
    let _turn = entropy(true);
    let (bar, _part) = claimed();
    let mut mem = Memory::new();
    let mut d = up(&bar, &mut mem).expect("brought up");
    clear_log();
    let before = given_back().len();
    let why = ended(&mut d, &[(0, notice(WHY_EJECT, 9)), ask(OP_HEALTHCHECK, &[])]);
    assert_eq!(why, format!("{EXITED} 0"), "the capsule ends cleanly");
    assert_eq!(given_back()[before..], [("device_release", 9)]);
    assert!(replies().is_empty(), "nothing after the notice was served");
    assert!(logged().contains(&format!("e1000e: {ASKED}")), "{:?}", logged());
    // SAFETY: RCTL and TCTL lie inside the window.
    let (rx, tx) = unsafe { (d.regs.r32(REG_RCTL), d.regs.r32(REG_TCTL)) };
    assert_eq!((rx & RCTL_EN, tx & TCTL_EN), (0, 0), "off the air first");
}

#[test]
fn a_notice_for_another_card_or_of_a_departure_is_not_an_eject() {
    assert_eq!(dgon_parse(&notice(WHY_EJECT, 9), 0), None, "nor is an eject a departure");
    let _turn = entropy(true);
    let (bar, _part) = claimed();
    let mut mem = Memory::new();
    let mut d = up(&bar, &mut mem).expect("brought up");
    let before = given_back().len();
    let quiet = [(0, notice(WHY_EJECT, 10)), (0, notice(WHY_GONE, 9)), ask(OP_HEALTHCHECK, &[])];
    let got = serve(&mut d, &quiet);
    assert_eq!(got.len(), 1, "only the request was answered");
    assert_eq!(status(&got[0].1), 0);
    assert_eq!(given_back().len(), before, "the card is kept");
}

#[test]
fn an_eject_notice_from_a_program_is_a_request_and_is_refused() {
    let _turn = entropy(true);
    let (bar, _part) = claimed();
    let mut mem = Memory::new();
    let mut d = up(&bar, &mut mem).expect("brought up");
    let before = given_back().len();
    let why = ended(&mut d, &[(7, notice(WHY_EJECT, 9))]);
    assert_eq!(why, SERVED);
    assert_eq!(given_back().len(), before, "the card is kept");
    let got = replies();
    assert_eq!((got.len(), status(&got[0].1)), (1, E_INVAL));
}
