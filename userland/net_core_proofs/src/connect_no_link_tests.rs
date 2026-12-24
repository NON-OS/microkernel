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
//! When net.core says no network card started: once, a minute after
//! A connect with no link is answered "not connected" and starts no reap.
//! Before, it read as a full table: the caller was told E_NO_SOCKET, waited
//! for room that was there, and net.core reaped and retried for nothing.

const OPEN: &str =
    include_str!("../../capsule_net_core/src/server/handlers/tcp/connect/open_socket.rs");
const REPLY: &str =
    include_str!("../../capsule_net_core/src/server/handlers/tcp/connect/reply_outcome.rs");
const HANDLE: &str =
    include_str!("../../capsule_net_core/src/server/handlers/tcp/connect/handle.rs");

#[test]
fn no_link_is_its_own_outcome() {
    assert!(OPEN.contains("None => ConnectOutcome::NoLink,"), "no interface is no link");
    let full = OPEN.matches("ConnectOutcome::TableFull").count();
    assert_eq!(full, 1, "only a table with no free handle is full");
}

#[test]
fn no_link_is_answered_not_connected() {
    let arm = REPLY.find("ConnectOutcome::NoLink").expect("answered");
    let start = REPLY[..arm].rfind('\n').map_or(0, |i| i + 1);
    let line = &REPLY[start..REPLY[arm..].find('\n').unwrap() + arm];
    assert!(line.contains("ConnectFailed"), "the arm that answers E_NOT_CONNECTED");
    let not_connected = REPLY[arm..].find("E_NOT_CONNECTED").unwrap();
    let no_socket = REPLY[arm..].find("E_NO_SOCKET").unwrap();
    assert!(not_connected < no_socket);
}

#[test]
fn only_a_full_table_is_reaped_and_tried_again() {
    let reap = HANDLE.find("reap_now()").expect("the reap");
    let arm = HANDLE[..reap].rfind("ConnectOutcome::").expect("its arm");
    assert!(HANDLE[arm..reap].starts_with("ConnectOutcome::TableFull =>"));
    assert!(!HANDLE.contains("NoLink =>"), "no reap for no link");
}
