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

//! The Wi-Fi state net.core gives the bar (OP_WIFI): one byte autojoin
//! keeps where it already looks at the card, answered without a driver
//! call, holding no network name or address.

use crate::wifi_state::{now, of, set, JOINED, JOINING, NO_CARD, OFF, SEARCHING, UNKNOWN};

fn source(rel: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_core/src");
    std::fs::read_to_string(root.join(rel)).expect(rel)
}

#[test]
fn the_values_are_the_ones_agreed_with_the_bar() {
    assert_eq!([UNKNOWN, NO_CARD, OFF, SEARCHING, JOINING, JOINED], [0, 1, 2, 3, 4, 5]);
    let ops = source("protocol/ops.rs");
    assert!(ops.contains("pub const OP_WIFI: u16 = 7;"));
    assert!(ops.contains("pub const MAGIC_NDHC: u32 = 0x4E44_4843;"));
}

#[test]
fn a_look_at_the_card_reads_as_one_state() {
    assert_eq!(of(false, false, false, Some(true)), Some(NO_CARD), "no card wins");
    assert_eq!(of(true, true, false, Some(true)), Some(OFF), "the Settings switch");
    assert_eq!(of(true, false, true, Some(false)), Some(OFF), "the card's own switch");
    assert_eq!(of(true, false, false, Some(true)), Some(JOINED));
    assert_eq!(of(true, false, false, Some(false)), Some(SEARCHING));
    assert_eq!(of(true, false, false, None), None, "a card that did not answer changes nothing");
}

#[test]
fn the_byte_answered_is_the_last_one_set() {
    for s in [NO_CARD, OFF, SEARCHING, JOINING, JOINED, UNKNOWN] {
        set(s);
        assert_eq!(now(), s);
    }
}

/* OP_WIFI is answered from the byte alone, one byte after the header, as
 * OP_REACH is: the dispatch never waits on the driver. */
#[test]
fn op_wifi_answers_one_byte_and_asks_no_driver() {
    let dispatch = source("server/handlers/dhcp_status.rs");
    let at = dispatch.find("OP_WIFI => {").expect("OP_WIFI is answered");
    let arm = &dispatch[at..at + dispatch[at..].find("\n        }").expect("end")];
    assert!(arm.contains("let body = [crate::autojoin::wifi_state::now()];"), "{arm}");
    assert!(arm.contains("reply(sender_pid, MAGIC_NDHC, OP_WIFI, E_OK, req.request_id, &body, tx)"));
    assert!(!dispatch.contains("nonos_wifi_client"), "no driver call while serving");
}

#[test]
fn autojoin_sets_it_where_it_already_looks() {
    let ready = source("autojoin/ready.rs");
    for s in ["set(NO_CARD);", "of(true, true, false, None)", "of(true, false, true, None)"] {
        assert!(ready.contains(s), "ready: {s}");
    }
    assert!(ready.contains("set_state(of(true, false, false, Some(joined)));"));
    assert!(ready.contains("stage_and_switch_within(CALL_MS)"), "one status call for both");
    assert!(!ready.contains("stage_within(CALL_MS)\n"), "not asked twice");
    let attempt = source("autojoin/attempt.rs");
    assert!(attempt.contains("set(super::wifi_state::JOINING);"));
    let link = source("autojoin/link.rs");
    assert!(
        link.contains("of(driver.is_some(), false, false, link.as_ref().map(|l| l.associated))")
    );
    let state = source("autojoin/wifi_state.rs");
    assert!(!state.contains("ssid") && !state.contains("[u8;"), "no name is kept");
}
