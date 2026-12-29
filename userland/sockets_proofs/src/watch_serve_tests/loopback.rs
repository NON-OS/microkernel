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

//! A loopback datagram rings the waiter of the socket it reaches, though
//! no transport reported anything: net.sockets alone holds that queue.

use super::world::world;
use super::{rung, watch_body, APP, WAITER};
use crate::loopback::dgram::deliver;
use crate::sockets::{Kind, LocalAddr4, SOCKETS};
use crate::watch::serve;
use crate::watch::table::{Ready, READ};

#[test]
fn a_loopback_datagram_rings_the_waiter_of_its_socket() {
    let _w = world();
    let key = SOCKETS.open(APP, Kind::Datagram).unwrap();
    SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port: 5354 });
        s.bound = true;
    });
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 4, WAITER)), Ok(0));
    let _ = rung();
    assert!(deliver(APP, 9, 5354, b"x"));
    let rang = rung();
    assert_eq!(rang.len(), 1, "one doorbell");
    assert_eq!((rang[0].0, &rang[0].2), (WAITER, &vec![Ready { token: 4, bits: READ }]));
}
