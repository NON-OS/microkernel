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

//! What reaches a stdout or stderr inbox is copied to the boot serial only
//! when the writer and the owner of that inbox both hold Debug: an inherited
//! stream carries a child to serial on its own Debug, never on its parent's.
//! The rule, and the writer it is asked of, read from the kernel source.

use super::route::mirrors_to_serial;

const WRITE: &str = include_str!("../../../../src/syscall/microkernel/stdout_write.rs");
const DELIVER: &str = include_str!("../../../../src/syscall/microkernel/stdout_deliver.rs");

#[test]
fn both_the_writer_and_the_owner_hold_debug() {
    assert!(mirrors_to_serial(true, true));
    assert!(!mirrors_to_serial(false, true), "a child on its parent's Debug");
    assert!(!mirrors_to_serial(true, false), "into an inbox of a process without it");
    assert!(!mirrors_to_serial(false, false));
}

#[test]
fn the_serial_copy_asks_the_rule_of_the_writer_and_the_owner() {
    assert!(WRITE.contains("pub(super) fn to_serial(writer: u32, owner: u32, bytes: &[u8])"));
    assert!(WRITE.contains("mirrors_to_serial(debug(writer), debug(owner))"));
    assert_eq!(DELIVER.matches("to_serial(writer, pid, bytes);").count(), 2);
}

#[test]
fn the_writer_is_carried_up_every_route() {
    assert!(DELIVER.contains("ErrStep::AsStdout => return deliver_from(writer, pid, bytes),"));
    assert_eq!(DELIVER.matches("into_inbox((writer, pid),").count(), 2);
    assert!(!DELIVER.contains("deliver(pid, bytes)\n            }"), "a hop that drops the writer");
}
