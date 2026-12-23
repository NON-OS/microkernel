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

//! The sockets: held, closed, run out and lapsed, their handles unique as
//! the generation wraps, and only capturing ones fed the ring.

use crate::clients::{Clients, LEASE_MS, MAX};

#[test]
fn a_socket_answers_its_own_holder_and_nobody_after_it_closes() {
    let mut c = Clients::default();
    let h = c.open(40, true, false, 0, 0).unwrap();
    assert!(c.get(h, 40, 1).is_some_and(|s| s.inject && !s.capture));
    assert!(c.get(h, 41, 1).is_none(), "another process's handle");
    assert!(!c.close(h, 41));
    assert!(c.close(h, 40) && !c.any());
    assert!(c.get(h, 40, 2).is_none(), "closed");
    let again = c.open(40, true, false, 0, 3).unwrap();
    assert_ne!(again, h, "the slot reused under a new handle");
    assert!(c.get(h, 40, 3).is_none(), "the old handle is not the new socket");
}

#[test]
fn sockets_run_out_and_an_unused_one_lapses() {
    let mut c = Clients::default();
    let hs: Vec<u32> =
        (0..MAX as u32).map(|p| c.open(100 + p, false, true, 0, 0).unwrap()).collect();
    assert_eq!(c.open(999, true, true, 0, 0), None, "full");
    assert_eq!(c.capturing().count(), MAX);
    assert!(c.get(hs[0], 100, LEASE_MS - 1).is_some(), "used, so renewed");
    assert!(c.expire(LEASE_MS, |_| true), "the rest lapse");
    assert!(c.get(hs[1], 101, LEASE_MS).is_none());
    assert!(c.get(hs[0], 100, LEASE_MS).is_some());
    assert!(c.expire(3 * LEASE_MS, |_| true) && !c.any(), "the last goes too");
    assert!(!c.expire(4 * LEASE_MS, |_| true), "nothing left to lapse");
    let mut d = Clients::default();
    let h = d.open(77, true, false, 0, 0).unwrap();
    assert!(!d.expire(1, |_| true), "alive and in lease");
    assert!(
        d.expire(1, |p| p != 77) && d.get(h, 77, 1).is_none(),
        "its holder ended: closed at once"
    );
}

#[test]
fn a_lease_runs_from_the_open_and_only_capturers_are_fed() {
    let mut c = Clients::default();
    let inject = c.open(50, true, false, 0, 50_000).unwrap();
    c.open(51, false, true, 0, 50_000).unwrap();
    assert!(!c.expire(50_001, |_| true), "a socket just opened has its lease");
    assert!(c.get(inject, 50, 50_002).is_some());
    assert_eq!(c.capturing().map(|s| s.pid).collect::<Vec<_>>(), vec![51]);
}

/// The generation wraps within its 24 bits, so every handle carries one and
/// a live handle is never the bare slot number.
#[test]
fn a_handle_never_loses_its_generation_as_it_wraps() {
    let mut c = Clients::default();
    for _ in 0..=0x00FF_FFFF {
        let h = c.open(60, false, false, 0, 0).unwrap();
        assert_ne!(h >> 8, 0, "{h:#x}");
        c.close(h, 60);
    }
}
