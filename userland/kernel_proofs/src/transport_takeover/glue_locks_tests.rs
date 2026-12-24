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

//! What a killed caller's failed asks may and may not decide. Its
//! transport failure reads as a refusal, never as an absent disk, and no disk
//! is kept for it after the boot disk's wait; and the entropy generator's lock
//! is never held across an ask of the capsule, so a caller killed in one
//! leaves no lock behind for every later caller to spin on.

use super::text::{between, code, tail};

const FOUND: &str = include_str!("../../../../src/hardware/block_device/found.rs");
// The pass runs in boot_loop.rs, select.rs takes its end to settle.rs.
const PASS: &str = include_str!("../../../../src/hardware/block_device/boot_loop.rs");
const TAKE: &str = include_str!("../../../../src/hardware/block_device/select.rs");
const SELECT: &str = include_str!("../../../../src/hardware/block_device/settle.rs");
const WAIT: &str = include_str!("../../../../src/hardware/block_device/wait.rs");
const FAST: &str = include_str!("../../../../src/security/entropy_capsule/fast.rs");
const ASK: &str = include_str!("../../../../src/security/entropy_capsule/client/ask.rs");

#[test]
fn a_killed_callers_failure_never_settles_the_disk() {
    let refused = between(FOUND, "BlockDeviceError::Stale", "_ => Found::Absent,");
    assert!(refused.contains(&code("| BlockDeviceError::TransportFailure")), "read as absent");
    assert!(refused.ends_with(&code("=> Found::Refused(e),")), "a refusal no longer refused");
    // A failed ask ends the pass undecided, and only a pass every driver
    // answered reaches the end: no disk kept for a killed caller (L81c).
    let arm = concat!(
        "Row::Unread(e) => { let Found::Refused(e) = Found::of(e) else",
        " { return Outcome::Pending(None) }; refused_now(); gave_up(b, e);",
        " return Outcome::Pending(Some(e)); }",
    );
    assert!(tail(PASS, "Row::Unread(e) => {").starts_with(&code(arm)), "a failed ask passed over");
    assert_eq!(code(TAKE).matches("settle(").count(), 1, "another way to the end");
    assert!(code(TAKE).contains(&code("Outcome::NoBootDisk(other) => settle(other, None),")));
    let end = concat!(
        "let Some((b, p, t)) = other else { return Err(none()) };",
        " let disk_refused = refused.is_some_and(|e| !of_caller(e));",
        " let waited = disk_refused && !caller_gone() && waited_for_boot_disk();",
        " let (named, own_copy, usb) = (partition().is_some(), store_from_boot_disk(),",
        " from_usb()); let end = other_disk(named, own_copy, usb, refused.is_some(), waited); said(end, [named, usb,",
        " own_copy], b); match (end, refused) { (Other::Keep, _) => Ok(keep(b, p, t)), (Other::Wait, Some(e)) => Err(e),",
        " (Other::Wait | Other::Leave, _) => Err(BlockDeviceError::Dead), } }",
    );
    assert_eq!(tail(SELECT, "let Some("), code(end), "a disk kept wrong");
    let stamp = "pub(super) fn refused_now() { if !caller_gone() { stamp(&SINCE, uptime_ms()); } }";
    assert_eq!(between(WAIT, "pub(super) fn refused_now", "pub(super) fn waited_"), code(stamp));
    let gone = concat!(
        "pub(super) fn caller_gone() -> bool { crate::process::current_pid()",
        ".is_some_and(|p| crate::process::scheduler::selection::is_dead(p)) }",
    );
    let c = code(WAIT);
    assert_eq!(&c[c.find(&code("pub(super) fn caller_gone(")).expect("gone")..], code(gone));
}

#[test]
fn the_generator_lock_is_let_go_across_the_reseed() {
    // The capsule is asked before STATE is taken and never waited on.
    let fill = between(FAST, "pub fn fill(", "let Some(state) = guard.as_mut() else");
    let ask = fill.find(&code("super::client::poll();")).expect("the capsule asked");
    let held = fill.find(&code("let mut guard = STATE.lock();")).expect("the lock taken");
    assert!(ask < held, "the capsule asked under STATE");
    assert_eq!(fill.matches("STATE.lock()").count(), 1, "STATE taken somewhere else too");
    assert!(!fill.contains("client::get_random"), "a round trip back inside the fill");
    let ask = code(ASK);
    assert!(ask.contains(&code("transport_nowait::{landed, post}")), "the ask waits");
    assert!(!ask.contains("round_trip") && !ask.contains("reply_wait"), "the ask waits");
}
