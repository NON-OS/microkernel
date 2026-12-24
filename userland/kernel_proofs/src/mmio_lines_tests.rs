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

//! MkMmioMap writes to the kernel console only what went wrong: a refusal
//! of the broker, with its errno, and a rollback that failed. A map that
//! succeeds says nothing, so a driver mapping and unmapping in a loop
//! cannot fill the console and the kept tail of it with lines that carry
//! nothing.

const MAP: &str = include_str!("../../../src/syscall/microkernel/mmio/map.rs");

/// Every console write of `src` and where it stands.
fn writes(src: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    for needle in
        ["serial::println(", "serial::print(", "serial::Line::new()", "log_info!(", "log_warn!("]
    {
        let mut from = 0;
        while let Some(i) = src[from..].find(needle) {
            out.push((from + i, needle));
            from += i + needle.len();
        }
    }
    out.sort();
    out
}

#[test]
fn a_map_writes_to_the_console_only_on_a_refusal_or_a_failed_rollback() {
    let refused = MAP.find("Err(e) => {").expect("the refusal of the broker");
    let refused_end = refused + MAP[refused..].find("return errno_for(e);").expect("its answer");
    let rollback =
        MAP.find("if broker::unmap_grant(pid, result.grant_id).is_err() {").expect("the rollback");
    let rollback_end = rollback + MAP[rollback..].find("return ERRNO_FAULT;").expect("its answer");
    let found = writes(MAP);
    assert_eq!(found.len(), 2, "MkMmioMap writes to the console at {found:?}");
    for (at, what) in found {
        let in_refusal = (refused..refused_end).contains(&at);
        let in_rollback = (rollback..rollback_end).contains(&at);
        assert!(in_refusal || in_rollback, "a {what} outside a failure, at byte {at}");
    }
}

#[test]
fn the_refusal_says_its_errno() {
    let refused = MAP.find("Err(e) => {").expect("the refusal of the broker");
    let arm = &MAP[refused..refused + MAP[refused..].find("return errno_for(e);").unwrap()];
    assert!(arm.contains("l.str(b\"[MMIO] err=\").dec(errno_for(e) as u64).end();"));
}
