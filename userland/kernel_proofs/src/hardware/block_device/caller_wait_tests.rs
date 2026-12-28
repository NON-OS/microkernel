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

//! A refusal of the caller says nothing of the disk
//! (src/hardware/block_device/refusal.rs): it starts no wait for
//! the give-up line in a walk (boot_loop.rs), and the end of a walk
//! (settle.rs) waits on nothing.

use super::refusal::{of_caller, of_the_disk};
use super::BlockDeviceError as E;
use crate::proofs_8::transport_takeover::text::{between, code};

const PASS: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const RULE: &str = include_str!("../../../../../src/hardware/block_device/boot_walk_rule.rs");
const END: &str = include_str!("../../../../../src/hardware/block_device/settle.rs");
const WAIT: &str = include_str!("../../../../../src/hardware/block_device/wait.rs");
const ROW: &str = include_str!("../../../../../src/hardware/block_device/boot_row.rs");

#[test]
fn only_the_two_refusals_of_the_caller_are_of_the_caller() {
    let all = [
        E::Dead,
        E::Stale,
        E::AccessDenied,
        E::InvalidArgument,
        E::OversizedRequest,
        E::OutOfRange,
        E::DeviceFailure,
        E::Unsupported,
        E::NoCallerPid,
        E::TransportFailure,
        E::ProtocolMismatch,
        E::BlockSize,
        E::NotReady,
        E::ReadOnly,
    ];
    let caller: Vec<E> = all.into_iter().filter(|&e| of_caller(e)).collect();
    assert_eq!(caller, [E::AccessDenied, E::NoCallerPid]);
}

#[test]
fn a_refusal_of_the_caller_starts_no_wait_in_a_pass_or_at_its_end() {
    let arm = between(PASS, "Step::Pending(Some((b, e))) => {", "gave_up(b, e);");
    let want = "Step::Pending(Some((b, e))) => { \
                let Found::Refused(e) = Found::of(e) else { return Outcome::Pending(None) }; \
                refused_now();";
    assert_eq!(arm, code(want));
    assert_eq!(code(PASS).matches("refused_now()").count(), 1);
    let rule = code(RULE);
    let caller = "RowClass::Unread(e) if of_caller(e) => return Step::Caller(e), \
                  RowClass::Unread(e) => return Step::Pending(Some((b, e))),";
    assert!(rule.contains(&code(caller)), "a caller refusal read as the disk");
    let end = code(END);
    assert!(end.contains(&code("let end = other_disk(named, own_copy, usb, false, false);")));
    assert!(!end.contains("refused") && !end.contains("waited"), "{end}");
    assert_eq!(code(WAIT).matches("wait_over()").count(), 1, "the clock decides something");
}

#[test]
fn a_refusal_of_the_caller_is_no_line_about_the_disk() {
    for e in [E::AccessDenied, E::NoCallerPid] {
        assert!(!of_the_disk(Some(e)), "{e:?} said as the disk");
    }
    for e in [E::Dead, E::NotReady, E::OutOfRange, E::DeviceFailure, E::Stale] {
        assert!(of_the_disk(Some(e)), "{e:?} not said");
    }
    assert!(of_the_disk(None), "a disk that answered is said");
    let row = code(ROW);
    let gate = "if of_the_disk(refused(&seen)) { say(b, &line(b, &seen)); }";
    assert!(row.contains(&code(gate)), "the disk line is said whatever refused");
    assert_eq!(row.matches("say(").count(), 1, "a disk line said on another path");
    let refused =
        between(ROW, "fn refused(seen: &Seen) -> Option<super::BlockDeviceError> {", "fn asked(");
    for arm in [
        "Seen::NoSize(e) | Seen::NoTable(_, e) => Some(e),",
        "Seen::At { got: Err(e), .. } => Some(e),",
    ] {
        assert!(refused.contains(&code(arm)), "{arm} not read as a refusal: {refused}");
    }
}
