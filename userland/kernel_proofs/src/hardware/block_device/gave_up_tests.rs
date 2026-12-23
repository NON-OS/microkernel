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

//! The lines of block selection, read out of the kernel source: the kept
//! disk names its tools extent, and a pass that gives up on a lone refused
//! disk says so once, after the boot disk wait, and returns as before.

use crate::proofs_8::transport_takeover::text::{between, code};

const GAVE_UP: &str = include_str!("../../../../../src/hardware/block_device/gave_up.rs");
const SELECT: &str = include_str!("../../../../../src/hardware/block_device/select.rs");
const WAIT: &str = include_str!("../../../../../src/hardware/block_device/wait.rs");
const KEPT: &str = include_str!("../../../../../src/hardware/block_device/kept.rs");
const ANNOUNCE: &str = include_str!("../../../../../src/hardware/block_device/announce.rs");

#[test]
fn the_give_up_line_is_said_once_and_only_after_the_wait() {
    let body = code(GAVE_UP);
    let caller = "let caller = matches!(e, BlockDeviceError::AccessDenied | \
                  BlockDeviceError::NoCallerPid);";
    let guard = "if caller || !wait_over() || TOLD.swap(true, Ordering::Relaxed) { return; }";
    assert!(body.contains(&code(caller)), "a refused caller spends the line");
    let at = body.find(&code(guard)).expect("the line is not held to the wait and once");
    assert!(at < body.find("println(").expect("a line"));
    assert_eq!(body.matches("println(").count(), 1);
    let over = "pub(super) fn wait_over() -> bool { over(&SINCE, uptime_ms(), BOOT_WAIT_MS) }";
    assert!(code(WAIT).contains(&code(over)), "asking the wait starts it");
}

#[test]
fn a_pass_that_gives_up_returns_the_refusal_as_before() {
    let arm = between(SELECT, "Found::Refused(e) => {", "pass.refused(");
    let want = "Found::Refused(e) => { refused_now(); if other.is_none() { gave_up(backend, e); \
                return Err(e); }";
    assert!(arm.starts_with(&code(want)), "{arm}");
    assert_eq!(code(SELECT).matches("gave_up(").count(), 1);
}

#[test]
fn the_kept_disk_line_names_its_tools_extent() {
    assert!(code(KEPT).contains(&code("SELECTED.call_once(|| (announce(b, &p, t), p, t)).0")));
    let a = code(ANNOUNCE);
    assert!(
        a.contains(&code("|e| format!(\"tools at LBA {} for {} sectors\", e.first, e.sectors),"))
    );
    assert!(a.contains(&code("|| String::from(\"no tools partition\"),")));
}
