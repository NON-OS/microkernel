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
const WALK: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const WAIT: &str = include_str!("../../../../../src/hardware/block_device/wait.rs");
const KEPT: &str = include_str!("../../../../../src/hardware/block_device/kept.rs");
const ANNOUNCE: &str = include_str!("../../../../../src/hardware/block_device/announce.rs");

#[test]
fn the_give_up_line_is_said_once_and_only_after_the_wait() {
    let body = code(GAVE_UP);
    let guard = "if of_caller(e) || !wait_over() || TOLD.swap(true, Ordering::Relaxed) { return; }";
    let at = body.find(&code(guard)).expect("the line is not held to the wait and once");
    assert!(at < body.find("println(").expect("a line"));
    assert_eq!(body.matches("println(").count(), 1);
    let over = "pub(super) fn wait_over() -> bool { over(&SINCE, uptime_ms(), BOOT_WAIT_MS) }";
    assert!(code(WAIT).contains(&code(over)), "asking the wait starts it");
}

#[test]
fn a_pass_that_gives_up_returns_the_refusal_as_before() {
    let arm = between(WALK, "refused_now();", "Outcome::NoBootDisk(other)");
    let want = "refused_now(); gave_up(b, e); return Outcome::Pending(Some(e));";
    assert!(arm.starts_with(&code(want)), "{arm}");
    assert_eq!(code(WALK).matches("gave_up(").count(), 1);
    let back = "Outcome::Pending(refused) => Err(refused.unwrap_or(BlockDeviceError::Dead)),";
    assert!(code(SELECT).contains(&code(back)), "the refusal is not returned");
}

#[test]
fn the_kept_disk_line_names_its_tools_extent() {
    let kept = "let k = SELECTED.call_once(|| (announce(b, &p, t), p, t, said(v))); (k.0, k.3)";
    assert!(code(KEPT).contains(&code(kept)));
    let a = code(ANNOUNCE);
    assert!(
        a.contains(&code("|e| format!(\"tools at LBA {} for {} sectors\", e.first, e.sectors),"))
    );
    assert!(a.contains(&code("|| String::from(\"no tools partition\"),")));
}
