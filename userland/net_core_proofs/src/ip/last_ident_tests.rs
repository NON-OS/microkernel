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

//! An echo's replies go only to the process that sent it: a poll from any
//! other process finds nothing.

use super::last_ident::{last_ident, owned_by, pack, remember_ident};

#[test]
fn only_the_sender_finds_its_identifier() {
    assert_eq!(owned_by(0, 42), None, "nothing sent yet");
    let slot = pack(42, 0x1234);
    assert_eq!(owned_by(slot, 42), Some(0x1234));
    for other in [0, 41, 43, u32::MAX] {
        assert_eq!(owned_by(slot, other), None, "pid {other} polled another's echo");
    }
    assert_eq!(owned_by(pack(u32::MAX, 0xFFFF), u32::MAX), Some(0xFFFF), "no bits lost at the top");
    assert_eq!(owned_by(pack(7, 0), 7), None, "identifier 0 is never bound");
}

#[test]
fn a_poll_by_another_process_does_not_reach_the_socket() {
    remember_ident(100, 0xBEEF);
    assert_eq!(last_ident(200), None, "a stranger's poll");
    assert_eq!(last_ident(100), Some(0xBEEF), "the sender's own");
    remember_ident(200, 0x0101);
    assert_eq!(last_ident(100), None, "the slot is the latest sender's");
    assert_eq!(last_ident(200), Some(0x0101));
}

/// The handlers hand the identifier and the asker together.
#[test]
fn send_and_poll_name_the_caller() {
    let send = include_str!("../../../capsule_net_core/src/server/handlers/ip/send.rs");
    let poll = include_str!("../../../capsule_net_core/src/server/handlers/ip/poll.rs");
    assert!(send.contains("remember_ident(sender_pid, ident);"));
    assert!(poll.contains("let Some(ident) = last_ident(sender_pid) else {"));
}
