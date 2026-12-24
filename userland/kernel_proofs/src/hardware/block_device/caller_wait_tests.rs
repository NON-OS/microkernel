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
//! the boot disk in a pass (boot_loop.rs) or at its end (settle.rs), so a
//! later pass cannot keep a disk that is not the boot disk with no grace.

use super::refusal::of_caller;
use super::BlockDeviceError as E;
use crate::proofs_8::transport_takeover::text::{between, code};

const PASS: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const END: &str = include_str!("../../../../../src/hardware/block_device/settle.rs");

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
    let arm = between(PASS, "Row::Unread(e) if of_caller(e)", "gave_up(b, e);");
    let want = "Row::Unread(e) if of_caller(e) => return Outcome::Caller(e), Row::Unread(e) => { \
                let Found::Refused(e) = Found::of(e) else { return Outcome::Pending(None) }; \
                refused_now();";
    assert_eq!(arm, code(want));
    assert_eq!(code(PASS).matches("refused_now()").count(), 1);
    let end = code(END);
    let disk = "let disk_refused = refused.is_some_and(|e| !of_caller(e));";
    let waited = "let waited = disk_refused && !caller_gone() && waited_for_boot_disk();";
    let at = |s: &str| end.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    assert!(at(disk) < at(waited));
    assert_eq!(end.matches("waited_for_boot_disk()").count(), 1);
}
