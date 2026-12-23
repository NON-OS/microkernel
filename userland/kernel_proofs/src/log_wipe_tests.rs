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

//! Both wipes clear the serial tail MkLogTail reads as well as the log ring,
//! never wait for either lock, and say when one was held (NKA-2026-044). The
//! power-off wipe's own order is run in power_end.

const TAIL: &str = include_str!("../../../src/sys/serial/tail.rs");
const PANIC: &str = include_str!("../../../src/security/zerostate/panic_wipe.rs");

fn at(src: &str, s: &str) -> usize {
    src.find(s).unwrap_or(usize::MAX)
}

#[test]
fn the_tail_wipe_takes_no_lock_it_would_wait_for_and_zeroes_both_buffers() {
    let wipe = &TAIL[at(TAIL, "pub fn wipe() -> bool {").min(TAIL.len())..];
    assert!(wipe.contains("FIRST.try_lock()") && wipe.contains("TAIL.try_lock()"));
    assert!(!wipe.replace("try_lock()", "").contains(".lock()"), "a wipe never waits");
    assert!(wipe.contains("h.bytes.fill(0);") && wipe.contains("t.bytes.fill(0);"));
}

#[test]
fn the_panic_clears_the_ring_then_the_tail_and_says_what_it_could_not() {
    let ring = at(PANIC, "if !crate::log::wipe_ram_log() {");
    let tail = at(PANIC, "if !crate::sys::serial::tail::wipe() {");
    assert!(ring < tail && tail < usize::MAX);
    let said = at(PANIC, "panic: kernel log not wiped: its lock was held");
    assert!(ring < said && said < tail);
    assert!(PANIC[tail..].contains("panic: serial tail not wiped: its lock was held"));
}
