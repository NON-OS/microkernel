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

//! A driver that misses an answer gets no calls for QUIET_MS, so a wedged
//! driver costs the audio service one wait, not one per call. Before, every
//! call waited its full second: each idle pass of the pump, each volume,
//! play and status request, and the move to the USB device every 2 s.

use crate::server::quiet::{Quiet, QUIET_MS};

const FIXED: u32 = 4300;
const USB: u32 = 4310;
const CALL: &str = include_str!("../../capsule_audio/src/sink/call.rs");
const CLIENT: &str = include_str!("../../capsule_audio/src/sink/client.rs");
const SWITCH: &str = include_str!("../../capsule_audio/src/sink/switch.rs");

/// Calls a driver that never answers would get in `span` ms if the service
/// asked every `every` ms, each call that is made waiting 1000 ms.
fn calls_made(q: &Quiet, port: u32, span: i64, every: i64) -> usize {
    let (mut now, mut made) = (0i64, 0usize);
    while now < span {
        if q.may_call(port, now) {
            made += 1;
            now += 1000;
            q.missed(port, now);
        }
        now += every;
    }
    made
}

#[test]
fn a_silent_driver_is_asked_once_in_its_quiet_spell() {
    let q = Quiet::new();
    assert_eq!(calls_made(&q, FIXED, QUIET_MS, 10), 1, "one wait, then none for the spell");
    let q = Quiet::new();
    let a_minute = calls_made(&q, FIXED, 60_000, 10);
    assert!(a_minute <= 60_000 / QUIET_MS as usize + 1, "{a_minute} waits in a minute");
}

#[test]
fn an_answer_ends_the_quiet_and_a_spell_ends_by_itself() {
    let q = Quiet::new();
    q.missed(FIXED, 100);
    assert!(!q.may_call(FIXED, 100 + QUIET_MS - 1));
    assert!(q.may_call(FIXED, 100 + QUIET_MS), "asked again once the spell is over");
    q.missed(FIXED, 200);
    q.answered(FIXED);
    assert!(q.may_call(FIXED, 201), "an answer clears it");
}

#[test]
fn the_usb_driver_keeps_the_same_rule_on_its_own() {
    let q = Quiet::new();
    q.missed(USB, 0);
    assert!(!q.may_call(USB, 1_000), "the re-ask every 2 s waits out the spell");
    assert!(q.may_call(FIXED, 1_000), "a silent USB driver does not quiet the fixed sink");
    for port in 1..=8 {
        q.missed(port, 0);
    }
    q.missed(USB, 10);
    assert!(!q.may_call(USB, 20), "a full table still quiets the driver that missed last");
}

#[test]
fn every_driver_call_goes_through_the_rule() {
    let ask = CALL.find("QUIET.may_call(").expect("the rule is asked");
    let call = CALL.find("ipc_call(port").expect("the call");
    assert!(ask < call, "asked before the call is made");
    assert!(CALL.contains("QUIET.missed(port"), "a missed answer starts a spell");
    assert!(CLIENT.contains("call(port, &tx[..n], &mut rx)?"), "status goes through the call");
    assert!(SWITCH.contains("ready_at(usb)"), "the USB re-ask asks through status");
}
