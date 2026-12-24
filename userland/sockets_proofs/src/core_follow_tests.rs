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

//! The doorbell of a net.core that restarted is taken (state.rs `follows`):
//! net.sockets kept the pid it found at discovery and dropped every
//! doorbell of the new one, so no watcher was woken until its own timeout.
//! A sender other than the pid kept is asked of the registry, and followed
//! only when it serves net.tcp now.

use std::cell::Cell;

use crate::state::follows;

#[test]
fn the_doorbell_of_a_restarted_core_is_taken_and_its_pid_kept() {
    assert_eq!(follows(71, 40, || Some(71)), Some(71));
}

#[test]
fn the_pid_kept_is_taken_without_asking_the_registry() {
    let asked = Cell::new(false);
    let now = || {
        asked.set(true);
        Some(40)
    };
    assert_eq!(follows(40, 40, now), Some(40));
    assert!(!asked.get());
}

#[test]
fn a_sender_that_does_not_serve_net_tcp_is_never_taken_for_net_core() {
    assert_eq!(follows(55, 40, || Some(71)), None, "another process");
    assert_eq!(follows(55, 40, || None), None, "no net.tcp registered");
    assert_eq!(follows(0, 0, || Some(0)), None, "the kernel");
}

#[test]
fn the_registry_is_asked_only_after_a_doorbell_header_reads() {
    let bell = include_str!("../../capsule_net_sockets/src/watch/serve_bell.rs");
    let header = bell.find("decode_header(msg)").expect("no header read");
    let core = bell.find("state::is_core(sender)").expect("no core check");
    assert!(header < core, "a client request would be asked of the registry");
}
